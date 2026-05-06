use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use changebot_core::{
    BranchName, BudgetDecision, ChangeRequestDraft, CheckCommand, CodeReviewInput, CodeReviewPlan,
    DelegationReceipt, DirtyState, Effect, ExternalAnalysisArtifact, ExternalAnalysisBounds,
    ExtractionCandidate, ExtractionExclusionReason, ExtractionRadarBounds, ExtractionRadarReport,
    ForgeCapabilities, ForgeKind, HermesRequest, OperatorBounds, OperatorStint,
    ParentVerificationStatus, PlanningInput, PostRunReviewSummary, PublicationMode,
    RadarCorrelationBounds, RadarCorrelationOverlap, RadarCorrelationPolicy,
    RadarCorrelationReport, ReceiptStatus, RepositoryRef, Result, ReviewCommentDraft,
    ReviewInlineSide, ReviewPatchDraft, ReviewPolicy, ReviewSummaryDraft, RunBounds,
    SideEffectKind, SideEffectReceipt, StintOutcome, TigerstyleAlertStatus, TigerstyleFinding,
    TigerstyleQualityReport, TigerstyleRadarBounds, TigerstyleRolloutProfile,
    TigerstyleThresholdPolicy, UpdateCandidate, UpdatePolicy, VerifiedCommitReceipt,
    plan_code_review_run, plan_update_run,
};
use changebot_std::github::{
    GithubAdapterConfig, GithubForgeClient, GithubTokenSource,
    UreqHttpTransport as GithubUreqHttpTransport,
};
use changebot_std::{
    CargoDiscoveryLimits, CargoManifestDiscovery, ChangeRequestResult, CommandExecutionPlan,
    CommandExecutionReport, CommandRunnerLimits, ExecutablePlanLimits,
    ExternalAnalysisArtifactSource, ExternalAnalysisArtifactsConfig,
    ExternalAnalysisArtifactsReport, ForgeClient, ForgejoAdapterConfig, ForgejoForgeClient,
    ForgejoTokenSource, GitPushRequest, GitWorktreeIsolationRequest, InMemoryForgeClient,
    PatchSeriesResult, PreparedPublicationReport, RadarCorrelationArtifactsConfig,
    ReasoningCliClient, ReasoningCliConfig, ReasoningCliProfile, ReasoningClient,
    ReviewCommentPublicationChannel, ReviewCommentResult, ReviewSubmissionResult,
    StdReasoningCommandRunner, TigerstyleFindingsArtifactSource, TigerstyleScannerConfig,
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
const REVIEW_SCHEDULE_PRE_RUN_FAILURE_FILE: &str = "review-schedule-pre-run-failure.json";
const REVIEW_SCHEDULE_LAST_STATUS_FILE: &str = "review-schedule-last-status.json";
const OPERATOR_STINT_FILE: &str = "operator-stint.json";
const REPO_RESUME_FILE: &str = "repo-resume.json";
const VERIFICATION_RECEIPTS_FILE: &str = "verification-receipts.json";
const DELEGATION_RECEIPTS_FILE: &str = "delegation-receipts.json";
const POST_RUN_REVIEW_FILE: &str = "post-run-review.json";
const MAX_PIPELINE_RESUME_DEPENDENCY_ENTRIES: usize = 4096;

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
    manifests: Vec<changebot_core::ManifestObservation>,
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
struct ReasoningAskReport {
    command: String,
    mode: String,
    purpose: changebot_core::HermesPurpose,
    status: String,
    raw_response: Option<String>,
    validated_summary: Option<String>,
    typed_response: Option<changebot_core::HermesResponse>,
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
    bounds: Option<ExternalAnalysisBounds>,
    #[serde(default)]
    max_artifact_bytes: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ExternalAnalysisInputArtifact {
    command: String,
    artifact_paths: Vec<String>,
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
}

impl ConfigLintKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::ExtractionRadar => "extraction-radar",
            Self::TigerstyleRadar => "tigerstyle-radar",
            Self::ExternalAnalysis => "external-analysis",
            Self::RadarCorrelate => "radar-correlate",
        }
    }

    fn nickel_field(self) -> &'static str {
        match self {
            Self::ExtractionRadar => "configs.extraction_radar",
            Self::TigerstyleRadar => "configs.tigerstyle_radar",
            Self::ExternalAnalysis => "configs.external_analysis",
            Self::RadarCorrelate => "configs.radar_correlate",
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
    HermesDryRun,
    HermesExecute,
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
    bounds: RunBounds,
    update_policy: UpdatePolicy,
    forge_capabilities: ForgeCapabilities,
    publication: ProviderPublicationPolicy,
    #[serde(default = "default_reasoning_policy")]
    reasoning: ReasoningOperatorPolicy,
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum ProviderKind {
    Forgejo,
    Gitea,
    GitHub,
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
}

fn default_reasoning_policy() -> ReasoningOperatorPolicy {
    ReasoningOperatorPolicy {
        cli: "hermes".to_owned(),
        binary: "hermes".to_owned(),
        model: None,
        provider: None,
        toolsets: None,
        timeout_secs: None,
        max_stdout_bytes: None,
        max_stderr_bytes: None,
    }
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
    #[serde(default)]
    reasoning: Option<ReasoningOperatorPolicy>,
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
        "apply" => run_apply(rest_args(args)?),
        "publish" => run_publish(rest_args(args)?),
        "orchestrate" => run_orchestrate(rest_args(args)?),
        "review-fetch" => run_review_fetch(rest_args(args)?),
        "review-orchestrate" => run_review_orchestrate(rest_args(args)?),
        "extraction-radar" => run_extraction_radar(rest_args(args)?),
        "tigerstyle-radar" => run_tigerstyle_radar(rest_args(args)?),
        "radar-correlate" => run_radar_correlate(rest_args(args)?),
        "external-analysis" => run_external_analysis(rest_args(args)?),
        "radar-demo" => run_radar_demo(rest_args(args)?),
        "pipeline" => run_pipeline(rest_args(args)?),
        "review-schedule" => run_review_schedule(rest_args(args)?),
        "operator-stint" => run_operator_stint(rest_args(args)?),
        "review" => run_review(rest_args(args)?),
        "hermes" => run_hermes(rest_args(args)?),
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
    let limits = CargoDiscoveryLimits {
        max_depth: options.u32_value("--max-depth")?.unwrap_or(12),
        max_manifests: options.u32_value("--max-manifests")?.unwrap_or(256),
    };
    let discovery = CargoManifestDiscovery::new(root.clone(), limits)?;
    let manifests = discovery.discover()?;
    let manifest_count = bounded_u32(manifests.len())?;
    let report = ScanReport {
        command: "scan".to_owned(),
        root: root.display().to_string(),
        manifest_count,
        manifests,
    };
    to_json(&report)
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
) -> Result<changebot_core::UpdatePlan> {
    let input: PlanInputFile = read_json_file(input_path)?;
    plan_from_input(input, config)
}

fn plan_from_input(
    input: PlanInputFile,
    config: Option<&OperatorConfig>,
) -> Result<changebot_core::UpdatePlan> {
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

fn run_apply(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let is_dry_run = options.has_flag("--dry-run");
    let should_execute = options.has_flag("--execute");
    validate_apply_mode(is_dry_run, should_execute, &options)?;
    let input_path = require_path(&options, "--plan")?;
    let root = options
        .path_value("--root")?
        .unwrap_or_else(|| PathBuf::from("."));
    let plan: changebot_core::UpdatePlan = read_json_file(&input_path)?;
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
        changebot_core::Error::InvalidPolicy {
            field: "publish.execution_report",
            reason: "publish requires an apply --execute report with execution_report evidence"
                .to_owned(),
        }
    })?;
    let provider = require_enabled_publication(&config.publication)?;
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

fn run_review_fetch(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let config_path = require_path(&options, "--config")?;
    let config: OperatorConfig = read_json_file(&config_path)?;
    validate_operator_config(&config)?;
    let change_request_id =
        options
            .string_value("--change-request")
            .ok_or(changebot_core::Error::InvalidPolicy {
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
        .map_err(|error| changebot_core::Error::InvalidPolicy {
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
    fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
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
        let id = change_request_id.ok_or(changebot_core::Error::InvalidPolicy {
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

    let orchestration_report = ReviewOrchestrationReport {
        command: "review-orchestrate".to_owned(),
        input_source: input_source.to_owned(),
        state_dir: state_dir.display().to_string(),
        review_input_path: review_input_path.display().to_string(),
        inline_anchor_coverage_path: inline_anchor_coverage_path.display().to_string(),
        review_report_path: review_report_path.display().to_string(),
        review_dashboard_path: review_dashboard_path.display().to_string(),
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
    fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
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
        serde_json::to_string(candidate).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "extraction_radar.reasoning_context",
            reason: error.to_string(),
        })?;
    Ok(HermesRequest {
        purpose: changebot_core::HermesPurpose::ClassifyExtractionCandidate,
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
        schema_version: "changebot.extraction-candidates.v1".to_owned(),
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
        let sample_args = args.get(1..).ok_or(changebot_core::Error::InvalidPolicy {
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
    fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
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
        serde_json::to_string(finding).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "tigerstyle_radar.reasoning_context",
            reason: error.to_string(),
        })?;
    Ok(HermesRequest {
        purpose: changebot_core::HermesPurpose::ClassifyTigerstyleFinding,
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
        schema_version: "changebot.tigerstyle-findings.v1".to_owned(),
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
        let sample_args = args.get(1..).ok_or(changebot_core::Error::InvalidPolicy {
            field: "argument",
            reason: "missing radar-correlate sample arguments".to_owned(),
        })?;
        return run_radar_correlate_sample(sample_args);
    }

    let options = parse_options(args)?;
    let config_path = require_path(&options, "--config")?;
    let state_dir = require_path(&options, "--state-dir")?;
    let config: RadarCorrelateConfigFile = read_json_file(&config_path)?;
    fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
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
        .ok_or_else(|| changebot_core::Error::InvalidPolicy {
            field: "pipeline_sarif.command",
            reason: "input report is missing command discriminator".to_owned(),
        })?;
    match command {
        "config lint" => {
            let report: ConfigLintReport = serde_json::from_value(raw).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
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
                changebot_core::Error::InvalidPolicy {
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
                changebot_core::Error::InvalidPolicy {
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
            "changebot.diagnostic".to_owned()
        } else {
            diagnostic.code.clone()
        };
        rules_by_code
            .entry(rule_id.clone())
            .or_insert_with(|| SarifRule {
                id: rule_id.clone(),
                name: rule_id.clone(),
                short_description: SarifMessage {
                    text: format!("Changebot diagnostic {rule_id}"),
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
                    name: "changebot".to_owned(),
                    information_uri: "https://github.com/NousResearch/changebot".to_owned(),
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
) -> std::result::Result<PipelineRunReport, Box<(changebot_core::Error, Option<PipelineRunReport>)>>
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
        let error = changebot_core::Error::InvalidPolicy {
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
        match config_lint_report_for_file(kind, &config_path) {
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

fn pipeline_run_stage_report(
    kind: ConfigLintKind,
    config_path: &Path,
    state_dir: &Path,
    status: &str,
    report_path: Option<PathBuf>,
    diagnostics: Vec<ConfigLintDiagnostic>,
) -> PipelineRunStageReport {
    PipelineRunStageReport {
        kind: kind.as_str().to_owned(),
        config_path: config_path.display().to_string(),
        state_dir: state_dir.display().to_string(),
        status: status.to_owned(),
        report_path: report_path.map(|path| path.display().to_string()),
        diagnostic_count: bounded_u32(diagnostics.len()).unwrap_or(u32::MAX),
        diagnostics,
    }
}

fn write_pipeline_run_junit_file(path: &Path, report: &PipelineRunReport) -> Result<()> {
    let content = pipeline_run_junit_xml(report);
    write_bounded_text_file(path, "junit_output_file", &content)
}

fn pipeline_run_junit_xml(report: &PipelineRunReport) -> String {
    let tests = report.stages.len();
    let skipped = report
        .stages
        .iter()
        .filter(|stage| stage.status == "skipped")
        .count();
    let failures = report
        .stages
        .iter()
        .filter(|stage| stage.status != "ok" && stage.status != "skipped")
        .count();
    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str(&format!(
        "<testsuite name=\"changebot.pipeline.run\" tests=\"{}\" failures=\"{}\" skipped=\"{}\" errors=\"0\">\n",
        tests, failures, skipped
    ));
    xml.push_str("  <properties>\n");
    xml.push_str(&format!(
        "    <property name=\"command\" value=\"{}\"/>\n",
        xml_escape_attr(&report.command)
    ));
    xml.push_str(&format!(
        "    <property name=\"status\" value=\"{}\"/>\n",
        xml_escape_attr(&report.status)
    ));
    xml.push_str(&format!(
        "    <property name=\"manifest_path\" value=\"{}\"/>\n",
        xml_escape_attr(&report.manifest_path)
    ));
    xml.push_str(&format!(
        "    <property name=\"diagnostic_count\" value=\"{}\"/>\n",
        report.diagnostic_count
    ));
    xml.push_str("  </properties>\n");
    for stage in &report.stages {
        xml.push_str(&format!(
            "  <testcase classname=\"changebot.pipeline\" name=\"{}\" file=\"{}\">\n",
            xml_escape_attr(&stage.kind),
            xml_escape_attr(&stage.config_path)
        ));
        if stage.status == "skipped" {
            xml.push_str(&format!(
                "    <skipped message=\"{}\"/>\n",
                xml_escape_attr("stage skipped by explicit resume")
            ));
        } else if stage.status != "ok" {
            xml.push_str(&format!(
                "    <failure message=\"{}\">{}</failure>\n",
                xml_escape_attr(&stage.status),
                xml_escape_text(&pipeline_run_stage_failure_text(stage))
            ));
        }
        if let Some(report_path) = &stage.report_path {
            xml.push_str(&format!(
                "    <system-out>{}</system-out>\n",
                xml_escape_text(report_path)
            ));
        }
        xml.push_str("  </testcase>\n");
    }
    xml.push_str("</testsuite>\n");
    xml
}

fn pipeline_run_stage_failure_text(stage: &PipelineRunStageReport) -> String {
    if stage.diagnostics.is_empty() {
        return format!("stage {} finished with status {}", stage.kind, stage.status);
    }
    stage
        .diagnostics
        .iter()
        .map(|diagnostic| {
            format!(
                "{}:{}:{}:{}",
                diagnostic.severity, diagnostic.field, diagnostic.code, diagnostic.message
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn xml_escape_attr(value: &str) -> String {
    xml_escape(value)
}

fn xml_escape_text(value: &str) -> String {
    xml_escape(value)
}

fn xml_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '\"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

fn pipeline_run_stage_state_dir(state_root: &Path, kind: ConfigLintKind) -> PathBuf {
    match kind {
        ConfigLintKind::ExtractionRadar => state_root.join("extraction"),
        ConfigLintKind::TigerstyleRadar => state_root.join("tigerstyle"),
        ConfigLintKind::ExternalAnalysis => state_root.join("external"),
        ConfigLintKind::RadarCorrelate => state_root.join("radar"),
    }
}

fn pipeline_run_stage_report_path(state_dir: &Path, kind: ConfigLintKind) -> PathBuf {
    match kind {
        ConfigLintKind::ExtractionRadar => state_dir.join("extraction-report.json"),
        ConfigLintKind::TigerstyleRadar => state_dir.join("tigerstyle-report.json"),
        ConfigLintKind::ExternalAnalysis => state_dir.join("external-analysis-report.json"),
        ConfigLintKind::RadarCorrelate => state_dir.join("radar-correlation-report.json"),
    }
}

fn resume_stage_report_is_valid(
    kind: ConfigLintKind,
    config_path: &Path,
    _state_dir: &Path,
    report_path: &Path,
) -> bool {
    if !report_path.is_file() || !resume_stage_report_has_expected_schema(kind, report_path) {
        return false;
    }
    let Ok(report_timestamp) = fs::metadata(report_path).and_then(|metadata| metadata.modified())
    else {
        return false;
    };
    let Some(newest_dependency_timestamp) = newest_resume_dependency_timestamp(kind, config_path)
    else {
        return false;
    };
    report_timestamp >= newest_dependency_timestamp
}

fn newest_resume_dependency_timestamp(
    kind: ConfigLintKind,
    config_path: &Path,
) -> Option<SystemTime> {
    let mut newest = newest_modified_time_for_path(config_path)?;
    for dependency_path in resume_stage_dependency_paths(kind, config_path)? {
        newest = newest.max(newest_modified_time_for_path(&dependency_path)?);
    }
    Some(newest)
}

fn newest_modified_time_for_path(path: &Path) -> Option<SystemTime> {
    let metadata = fs::metadata(path).ok()?;
    if metadata.is_file() {
        return metadata.modified().ok();
    }
    if !metadata.is_dir() {
        return None;
    }
    let mut newest = metadata.modified().ok()?;
    let mut stack = vec![path.to_path_buf()];
    let mut visited = 0usize;
    while let Some(current) = stack.pop() {
        visited = visited.checked_add(1)?;
        if visited > MAX_PIPELINE_RESUME_DEPENDENCY_ENTRIES {
            return None;
        }
        let entries = fs::read_dir(&current).ok()?;
        for entry in entries {
            let entry = entry.ok()?;
            let entry_metadata = entry.metadata().ok()?;
            newest = newest.max(entry_metadata.modified().ok()?);
            if entry_metadata.is_dir() {
                stack.push(entry.path());
            }
        }
    }
    Some(newest)
}

fn resume_stage_dependency_paths(kind: ConfigLintKind, config_path: &Path) -> Option<Vec<PathBuf>> {
    match kind {
        ConfigLintKind::ExtractionRadar => {
            let config: ExtractionRadarConfigFile = read_json_file(config_path).ok()?;
            Some(vec![PathBuf::from(config.scanner_output_path)])
        }
        ConfigLintKind::TigerstyleRadar => {
            let config: TigerstyleRadarConfigFile = read_json_file(config_path).ok()?;
            let mut paths = vec![PathBuf::from(config.repository_root)];
            if let Some(fixture_path) = config.fixture_path {
                paths.push(PathBuf::from(fixture_path));
            }
            Some(paths)
        }
        ConfigLintKind::ExternalAnalysis => {
            let config: ExternalAnalysisConfigFile = read_json_file(config_path).ok()?;
            Some(
                config
                    .artifact_paths
                    .into_iter()
                    .map(PathBuf::from)
                    .collect(),
            )
        }
        ConfigLintKind::RadarCorrelate => {
            let config: RadarCorrelateConfigFile = read_json_file(config_path).ok()?;
            let mut paths = vec![PathBuf::from(config.extraction_candidates_path)];
            paths.extend(
                config
                    .tigerstyle_findings
                    .into_iter()
                    .map(|source| PathBuf::from(source.path)),
            );
            paths.extend(
                config
                    .external_analysis
                    .into_iter()
                    .map(|source| PathBuf::from(source.path)),
            );
            Some(paths)
        }
    }
}

fn resume_stage_report_has_expected_schema(kind: ConfigLintKind, report_path: &Path) -> bool {
    let Ok(report): std::result::Result<serde_json::Value, _> = read_json_file(report_path) else {
        return false;
    };
    match kind {
        ConfigLintKind::ExtractionRadar => {
            report
                .get("candidates")
                .and_then(|value| value.as_array())
                .is_some()
                && report
                    .get("summary")
                    .and_then(|value| value.as_object())
                    .is_some()
        }
        ConfigLintKind::TigerstyleRadar => {
            report
                .get("runner")
                .and_then(|value| value.as_object())
                .is_some()
                && report
                    .get("policy")
                    .and_then(|value| value.as_object())
                    .is_some()
                && report
                    .get("findings")
                    .and_then(|value| value.as_array())
                    .is_some()
        }
        ConfigLintKind::ExternalAnalysis => {
            report.get("command").and_then(|value| value.as_str()) == Some("external-analysis")
                && report
                    .get("accepted_count")
                    .and_then(|value| value.as_u64())
                    .is_some()
                && report
                    .get("source_artifact_refs")
                    .and_then(|value| value.as_array())
                    .is_some()
        }
        ConfigLintKind::RadarCorrelate => {
            report
                .get("input")
                .and_then(|value| value.as_object())
                .is_some()
                && report
                    .get("report")
                    .and_then(|value| value.as_object())
                    .is_some()
                && report
                    .get("dashboard")
                    .and_then(|value| value.as_object())
                    .is_some()
        }
    }
}

fn run_pipeline_stage(
    kind: ConfigLintKind,
    config_path: &Path,
    state_dir: &Path,
) -> Result<PathBuf> {
    let mut args = vec![
        kind.as_str().to_owned(),
        "--config".to_owned(),
        config_path.display().to_string(),
        "--state-dir".to_owned(),
        state_dir.display().to_string(),
    ];
    if matches!(
        kind,
        ConfigLintKind::ExtractionRadar
            | ConfigLintKind::TigerstyleRadar
            | ConfigLintKind::RadarCorrelate
    ) {
        args.push("--hermes-dry-run".to_owned());
    }
    let _output = run_cli(&args)?;
    Ok(pipeline_run_stage_report_path(state_dir, kind))
}

fn pipeline_lint_report_from_manifest(
    manifest_path: &Path,
) -> std::result::Result<PipelineLintReport, Box<(changebot_core::Error, Option<PipelineLintReport>)>>
{
    let manifest: PipelineLintManifest =
        read_json_file(manifest_path).map_err(|error| Box::new((error, None)))?;
    let ordered_exports = validate_pipeline_lint_manifest(&manifest).map_err(|error| {
        let diagnostic = config_lint_diagnostic_from_error(&error);
        let report = pipeline_lint_report(manifest_path, "error", Vec::new(), vec![diagnostic]);
        Box::new((error, Some(report)))
    })?;

    let mut stages = Vec::new();
    for (kind, path) in ordered_exports {
        match config_lint_report_for_file(kind, &path) {
            Ok(stage_report) => stages.push(stage_report),
            Err(boxed) => {
                let (error, stage_report) = *boxed;
                stages.push(stage_report);
                let diagnostics = stages
                    .iter()
                    .flat_map(|stage| stage.diagnostics.iter().cloned())
                    .collect();
                let report = pipeline_lint_report(manifest_path, "error", stages, diagnostics);
                return Err(Box::new((error, Some(report))));
            }
        }
    }

    Ok(pipeline_lint_report(
        manifest_path,
        "ok",
        stages,
        Vec::new(),
    ))
}

fn pipeline_lint_report(
    manifest_path: &Path,
    status: &str,
    stages: Vec<ConfigLintReport>,
    diagnostics: Vec<ConfigLintDiagnostic>,
) -> PipelineLintReport {
    PipelineLintReport {
        command: "pipeline lint".to_owned(),
        mode: "read-only".to_owned(),
        manifest_path: manifest_path.display().to_string(),
        status: status.to_owned(),
        stage_count: bounded_u32(stages.len()).unwrap_or(u32::MAX),
        diagnostic_count: bounded_u32(diagnostics.len()).unwrap_or(u32::MAX),
        stages,
        diagnostics,
    }
}

fn validate_pipeline_lint_manifest(
    manifest: &PipelineLintManifest,
) -> Result<Vec<(ConfigLintKind, PathBuf)>> {
    if manifest.schema_version != "changebot.nickel-pipeline.v1" {
        return invalid_policy(
            "pipeline_lint.schema_version",
            format!(
                "unsupported pipeline manifest schema `{}`",
                manifest.schema_version
            ),
        );
    }
    if manifest.lint_order.is_empty() {
        return invalid_policy("pipeline_lint.lint_order", "lint order must not be empty");
    }
    if manifest.lint_order.len() > 8 {
        return invalid_policy("pipeline_lint.lint_order", "lint order exceeds 8 stages");
    }
    if manifest.config_exports.len() > 8 {
        return invalid_policy(
            "pipeline_lint.config_exports",
            "config exports exceed 8 stages",
        );
    }

    let mut seen_exports = BTreeSet::new();
    for export in &manifest.config_exports {
        let kind = parse_config_lint_kind(&export.kind)?;
        if !seen_exports.insert(export.kind.as_str()) {
            return invalid_policy(
                "pipeline_lint.config_exports.kind",
                format!("duplicate pipeline export kind `{}`", export.kind),
            );
        }
        if export.field != kind.nickel_field() {
            return invalid_policy(
                "pipeline_lint.config_exports.field",
                format!(
                    "pipeline export kind `{}` must use field `{}`",
                    kind.as_str(),
                    kind.nickel_field()
                ),
            );
        }
        if export.path.is_empty() {
            return invalid_policy(
                "pipeline_lint.config_exports.path",
                format!("pipeline export kind `{}` has empty path", kind.as_str()),
            );
        }
    }

    let mut seen_order = BTreeSet::new();
    let mut ordered = Vec::new();
    for kind_name in &manifest.lint_order {
        let kind = parse_config_lint_kind(kind_name)?;
        if !seen_order.insert(kind_name.as_str()) {
            return invalid_policy(
                "pipeline_lint.lint_order.kind",
                format!("duplicate pipeline lint order kind `{kind_name}`"),
            );
        }
        let export = manifest
            .config_exports
            .iter()
            .find(|export| export.kind == *kind_name)
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "pipeline_lint.lint_order",
                reason: format!("missing pipeline export for ordered kind `{kind_name}`"),
            })?;
        ordered.push((kind, PathBuf::from(&export.path)));
    }

    if seen_exports != seen_order {
        return invalid_policy(
            "pipeline_lint.config_exports",
            "pipeline config exports must match lint order kinds exactly",
        );
    }

    Ok(ordered)
}

fn run_radar_demo(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let output_dir = require_path(&options, "--output-dir")?;
    fs::create_dir_all(&output_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "radar_demo.output_dir",
        reason: error.to_string(),
    })?;

    let external_source = RadarDemoExternalSource::from_options(&options)?;
    let fixture_dir = output_dir.join("fixtures");
    let config_dir = output_dir.join("configs");
    let state_dir = output_dir.join("state");
    let repo_dir = fixture_dir.join("repo-a");
    let repo_src_dir = repo_dir.join("src");
    fs::create_dir_all(&repo_src_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "radar_demo.repo_dir",
        reason: error.to_string(),
    })?;
    fs::create_dir_all(&config_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "radar_demo.config_dir",
        reason: error.to_string(),
    })?;
    fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "radar_demo.state_dir",
        reason: error.to_string(),
    })?;

    let repo_file = repo_src_dir.join("lib.rs");
    let scanner_path = fixture_dir.join("extraction-scanner.json");
    let tigerstyle_fixture_path = fixture_dir.join("tigerstyle.ndjson");
    let external_artifact_path = fixture_dir.join("external-analysis-artifact.json");
    let vericoder_trajectory_path = fixture_dir.join("vericoder-trajectory-record.json");
    let vericoder_wrap_report_path = state_dir
        .join("external")
        .join("vericoder-wrap-report.json");
    let extraction_config_path = config_dir.join("extraction-radar.json");
    let tigerstyle_config_path = config_dir.join("tigerstyle-radar.json");
    let external_config_path = config_dir.join("external-analysis.json");
    let radar_config_path = config_dir.join("radar-correlate.json");

    write_bounded_text_file(
        &repo_file,
        "radar_demo.repo_file",
        &radar_demo_source_file(),
    )?;
    write_json_file(&scanner_path, &radar_demo_scanner_json())?;
    write_bounded_text_file(
        &tigerstyle_fixture_path,
        "radar_demo.tigerstyle_fixture",
        radar_demo_tigerstyle_ndjson(),
    )?;
    match external_source {
        RadarDemoExternalSource::Normalized => {
            write_json_file(
                &external_artifact_path,
                &radar_demo_external_analysis_json(),
            )?;
        }
        RadarDemoExternalSource::VericoderWrapper => {
            write_json_file(
                &vericoder_trajectory_path,
                &radar_demo_vericoder_trajectory_json(),
            )?;
        }
    }

    let extraction_config = ExtractionRadarConfigFile {
        scanner_output_path: scanner_path.display().to_string(),
        bounds: Some(ExtractionRadarBounds::conservative_default()),
        reasoning_bounds: Some(RunBounds::conservative_default()),
    };
    let tigerstyle_config = TigerstyleRadarConfigFile {
        repository_root: repo_dir.display().to_string(),
        fixture_path: Some(tigerstyle_fixture_path.display().to_string()),
        command_args: Some(vec![
            "cargo".to_owned(),
            "tigerstyle".to_owned(),
            "check".to_owned(),
            "--output-format".to_owned(),
            "json".to_owned(),
        ]),
        tool_version: Some("demo-fixture".to_owned()),
        policy: Some(TigerstyleThresholdPolicy {
            profile: TigerstyleRolloutProfile::BoundaryFirst,
            max_error_findings: 1,
            max_warning_findings: 3,
            fail_on_tool_failure: true,
        }),
        bounds: Some(TigerstyleRadarBounds::conservative_default()),
        reasoning_bounds: Some(RunBounds::conservative_default()),
    };
    let external_config = ExternalAnalysisConfigFile {
        artifact_paths: vec![external_artifact_path.display().to_string()],
        bounds: Some(ExternalAnalysisBounds::conservative_default()),
        max_artifact_bytes: Some(65_536),
    };
    let radar_config = RadarCorrelateConfigFile {
        extraction_candidates_path: state_dir
            .join("extraction")
            .join("extraction-candidates.json")
            .display()
            .to_string(),
        tigerstyle_findings: vec![RadarCorrelateTigerstyleSourceConfig {
            repository_id: "repo-a".to_owned(),
            path: state_dir
                .join("tigerstyle")
                .join("tigerstyle-findings.json")
                .display()
                .to_string(),
        }],
        external_analysis: vec![RadarCorrelateExternalAnalysisSourceConfig {
            path: state_dir
                .join("external")
                .join("external-analysis-report.json")
                .display()
                .to_string(),
        }],
        external_analysis_bounds: Some(ExternalAnalysisBounds::conservative_default()),
        policy: Some(RadarCorrelationPolicy::conservative_default()),
        bounds: Some(RadarCorrelationBounds::conservative_default()),
        reasoning_bounds: Some(RunBounds::conservative_default()),
        max_artifact_bytes: Some(1024 * 1024),
        max_dashboard_candidate_ids: Some(8),
    };

    write_json_file(&extraction_config_path, &extraction_config)?;
    write_json_file(&tigerstyle_config_path, &tigerstyle_config)?;
    write_json_file(&external_config_path, &external_config)?;
    write_json_file(&radar_config_path, &radar_config)?;

    let pipeline_paths = RadarDemoPipelinePaths {
        extraction_config_path: &extraction_config_path,
        tigerstyle_config_path: &tigerstyle_config_path,
        external_config_path: &external_config_path,
        radar_config_path: &radar_config_path,
        state_dir: &state_dir,
        vericoder_trajectory_path: &vericoder_trajectory_path,
        external_artifact_path: &external_artifact_path,
        vericoder_wrap_report_path: &vericoder_wrap_report_path,
    };
    let run_commands = radar_demo_run_commands(&pipeline_paths, external_source);
    let readme_path = output_dir.join("README.md");
    write_bounded_text_file(
        &readme_path,
        "radar_demo.readme",
        &radar_demo_readme(&run_commands),
    )?;

    let run_reports = if options.has_flag("--run") {
        run_radar_demo_pipeline(&pipeline_paths, external_source)?
    } else {
        Vec::new()
    };
    let mode = if run_reports.is_empty() {
        "write"
    } else {
        "run"
    };

    let report = RadarDemoReport {
        command: "radar-demo".to_owned(),
        mode: mode.to_owned(),
        output_dir: output_dir.display().to_string(),
        external_source: external_source.as_str().to_owned(),
        fixture_paths: radar_demo_fixture_paths(
            &repo_file,
            &scanner_path,
            &tigerstyle_fixture_path,
            &external_artifact_path,
            &vericoder_trajectory_path,
            external_source,
        ),
        config_paths: vec![
            extraction_config_path.display().to_string(),
            tigerstyle_config_path.display().to_string(),
            external_config_path.display().to_string(),
            radar_config_path.display().to_string(),
            readme_path.display().to_string(),
        ],
        state_dirs: vec![
            state_dir.join("extraction").display().to_string(),
            state_dir.join("tigerstyle").display().to_string(),
            state_dir.join("external").display().to_string(),
            state_dir.join("radar").display().to_string(),
        ],
        run_commands,
        run_reports,
    };
    to_json(&report)
}

fn run_radar_demo_pipeline(
    paths: &RadarDemoPipelinePaths<'_>,
    external_source: RadarDemoExternalSource,
) -> Result<Vec<RadarDemoRunReport>> {
    let extraction_state = paths.state_dir.join("extraction");
    let tigerstyle_state = paths.state_dir.join("tigerstyle");
    let external_state = paths.state_dir.join("external");
    let radar_state = paths.state_dir.join("radar");

    let _extraction = run_cli(&[
        "extraction-radar".to_owned(),
        "--config".to_owned(),
        paths.extraction_config_path.display().to_string(),
        "--state-dir".to_owned(),
        extraction_state.display().to_string(),
        "--hermes-dry-run".to_owned(),
    ])?;
    let _tigerstyle = run_cli(&[
        "tigerstyle-radar".to_owned(),
        "--config".to_owned(),
        paths.tigerstyle_config_path.display().to_string(),
        "--state-dir".to_owned(),
        tigerstyle_state.display().to_string(),
        "--hermes-dry-run".to_owned(),
    ])?;
    let wrapper_report = if external_source == RadarDemoExternalSource::VericoderWrapper {
        let _wrapper = run_cli(&[
            "external-analysis".to_owned(),
            "wrap-vericoder".to_owned(),
            "--trajectory".to_owned(),
            paths.vericoder_trajectory_path.display().to_string(),
            "--trajectory-digest".to_owned(),
            radar_demo_vericoder_trajectory_digest().to_owned(),
            "--repository-id".to_owned(),
            "repo-a".to_owned(),
            "--selected-text-digest".to_owned(),
            radar_demo_vericoder_selected_text_digest().to_owned(),
            "--output".to_owned(),
            paths.external_artifact_path.display().to_string(),
            "--report".to_owned(),
            paths.vericoder_wrap_report_path.display().to_string(),
        ])?;
        Some(RadarDemoRunReport {
            command: "external-analysis wrap-vericoder".to_owned(),
            state_dir: external_state.display().to_string(),
            report_path: paths.vericoder_wrap_report_path.display().to_string(),
        })
    } else {
        None
    };
    let _external = run_cli(&[
        "external-analysis".to_owned(),
        "--config".to_owned(),
        paths.external_config_path.display().to_string(),
        "--state-dir".to_owned(),
        external_state.display().to_string(),
    ])?;
    let _radar = run_cli(&[
        "radar-correlate".to_owned(),
        "--config".to_owned(),
        paths.radar_config_path.display().to_string(),
        "--state-dir".to_owned(),
        radar_state.display().to_string(),
        "--hermes-dry-run".to_owned(),
    ])?;

    let mut reports = vec![
        RadarDemoRunReport {
            command: "extraction-radar".to_owned(),
            state_dir: extraction_state.display().to_string(),
            report_path: extraction_state
                .join("extraction-report.json")
                .display()
                .to_string(),
        },
        RadarDemoRunReport {
            command: "tigerstyle-radar".to_owned(),
            state_dir: tigerstyle_state.display().to_string(),
            report_path: tigerstyle_state
                .join("tigerstyle-report.json")
                .display()
                .to_string(),
        },
    ];
    if let Some(wrapper_report) = wrapper_report {
        reports.push(wrapper_report);
    }
    reports.push(RadarDemoRunReport {
        command: "external-analysis".to_owned(),
        state_dir: external_state.display().to_string(),
        report_path: external_state
            .join("external-analysis-report.json")
            .display()
            .to_string(),
    });
    reports.push(RadarDemoRunReport {
        command: "radar-correlate".to_owned(),
        state_dir: radar_state.display().to_string(),
        report_path: radar_state
            .join("radar-correlation-report.json")
            .display()
            .to_string(),
    });
    Ok(reports)
}

fn radar_demo_run_commands(
    paths: &RadarDemoPipelinePaths<'_>,
    external_source: RadarDemoExternalSource,
) -> Vec<String> {
    let mut commands = vec![
        format!(
            "changebot extraction-radar --config {} --state-dir {} --hermes-dry-run",
            paths.extraction_config_path.display(),
            paths.state_dir.join("extraction").display()
        ),
        format!(
            "changebot tigerstyle-radar --config {} --state-dir {} --hermes-dry-run",
            paths.tigerstyle_config_path.display(),
            paths.state_dir.join("tigerstyle").display()
        ),
    ];
    if external_source == RadarDemoExternalSource::VericoderWrapper {
        commands.push(format!(
            "changebot external-analysis wrap-vericoder --trajectory {} --trajectory-digest {} --repository-id repo-a --selected-text-digest {} --output {} --report {}",
            paths.vericoder_trajectory_path.display(),
            radar_demo_vericoder_trajectory_digest(),
            radar_demo_vericoder_selected_text_digest(),
            paths.external_artifact_path.display(),
            paths.vericoder_wrap_report_path.display()
        ));
    }
    commands.push(format!(
        "changebot external-analysis --config {} --state-dir {}",
        paths.external_config_path.display(),
        paths.state_dir.join("external").display()
    ));
    commands.push(format!(
        "changebot radar-correlate --config {} --state-dir {} --hermes-dry-run",
        paths.radar_config_path.display(),
        paths.state_dir.join("radar").display()
    ));
    commands
}

fn radar_demo_fixture_paths(
    repo_file: &Path,
    scanner_path: &Path,
    tigerstyle_fixture_path: &Path,
    external_artifact_path: &Path,
    vericoder_trajectory_path: &Path,
    external_source: RadarDemoExternalSource,
) -> Vec<String> {
    let mut paths = vec![
        repo_file.display().to_string(),
        scanner_path.display().to_string(),
        tigerstyle_fixture_path.display().to_string(),
        external_artifact_path.display().to_string(),
    ];
    if external_source == RadarDemoExternalSource::VericoderWrapper {
        paths.push(vericoder_trajectory_path.display().to_string());
    }
    paths
}

fn radar_demo_readme(run_commands: &[String]) -> String {
    let mut readme = "# Changebot radar demo fixture\n\nRun these commands from any checkout with `changebot` on PATH:\n\n```sh\n".to_owned();
    for command in run_commands {
        readme.push_str(command);
        readme.push('\n');
    }
    readme.push_str("```\n");
    readme
}

fn radar_demo_source_file() -> String {
    let mut source = String::new();
    for line in 1..=50 {
        source.push_str(&format!("pub fn line_{line}() {{}}\n"));
    }
    source
}

fn radar_demo_tigerstyle_ndjson() -> &'static str {
    r#"{"version":1,"index":"F1","lint":"no_unwrap","group":"tigerstyle::safety","severity":"error","file":"src/lib.rs","line":12,"column":1,"message":"avoid unwrap","suggestion":"use ?","applicability":"MaybeIncorrect","principle":"Handle All Errors","crate_name":"changebot"}
{"version":1,"index":"F2","lint":"compound_assertion","group":"tigerstyle::safety","severity":"warning","file":"src/lib.rs","line":20,"column":1,"message":"split assertion","suggestion":"assert!(a);","applicability":"MachineApplicable","principle":"Assertion Density","crate_name":"changebot"}
"#
}

fn radar_demo_scanner_json() -> serde_json::Value {
    serde_json::json!({
        "schema_version": "changebot.extraction-scanner.v1",
        "backend": "fixture-scanner",
        "clusters": [{
            "cluster_id": "shared-helper",
            "duplicated_lines": 24,
            "duplicated_tokens": 160,
            "similarity_ppm": 940000,
            "regions": [
                {
                    "repository_id": "repo-a",
                    "file_path": "src/lib.rs",
                    "language": "rust",
                    "start_line": 10,
                    "end_line": 33,
                    "line_count": 24,
                    "token_count": 80,
                    "selected_text_digest": radar_demo_vericoder_selected_text_digest()
                },
                {
                    "repository_id": "repo-b",
                    "file_path": "src/util.rs",
                    "language": "rust",
                    "start_line": 4,
                    "end_line": 27,
                    "line_count": 24,
                    "token_count": 80,
                    "selected_text_digest": "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
                }
            ]
        }]
    })
}

fn radar_demo_external_analysis_json() -> serde_json::Value {
    serde_json::json!({
        "schema_version": "changebot.external-analysis.v1",
        "artifact_id": "external-analysis-1",
        "provenance": {
            "tool_kind": "VericoderMvp",
            "tool_version": "0.1.0",
            "invocation_id": "invocation-1",
            "backend_id": "vericoder-mvp",
            "profile_id": "proof-trajectory-import",
            "capabilities": ["ReadOnlyAnalysis", "ProofChecking"]
        },
        "source_artifacts": [{
            "artifact_id": "vericoder-trajectory",
            "path": "artifacts/vericoder-trajectory.json",
            "digest": "sha256:0123456789abcdef",
            "schema_version": "vericoder.trajectory.v1"
        }],
        "observations": [{
            "observation_id": "obs-1",
            "kind": "ProofTrajectory",
            "span": {
                "repository_id": "repo-a",
                "file_path": "src/lib.rs",
                "start_line": 12,
                "end_line": 20,
                "selected_text_digest": radar_demo_vericoder_selected_text_digest()
            },
            "evidence_refs": [{
                "artifact_id": "vericoder-trajectory",
                "path": "artifacts/vericoder-trajectory.json",
                "digest": "sha256:0123456789abcdef",
                "schema_version": "vericoder.trajectory.v1"
            }],
            "confidence_ppm": 900000,
            "reason_code": "proof-accepted",
            "summary": "Vericoder-style proof trajectory accepted for bounded span",
            "bounded_snippet": null
        }],
        "diagnostics": [{
            "severity": "Info",
            "reason_code": "imported",
            "message": "artifact imported",
            "evidence_ref": {
                "artifact_id": "vericoder-trajectory",
                "path": "artifacts/vericoder-trajectory.json",
                "digest": "sha256:0123456789abcdef",
                "schema_version": "vericoder.trajectory.v1"
            }
        }],
        "no_mutation": {
            "status": "Verified",
            "evidence_refs": [{
                "artifact_id": "vericoder-trajectory",
                "path": "artifacts/vericoder-trajectory.json",
                "digest": "sha256:0123456789abcdef",
                "schema_version": "vericoder.trajectory.v1"
            }],
            "reason_code": null
        }
    })
}

fn radar_demo_vericoder_selected_text_digest() -> &'static str {
    "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
}

fn radar_demo_vericoder_trajectory_digest() -> &'static str {
    "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"
}

fn radar_demo_vericoder_trajectory_json() -> serde_json::Value {
    serde_json::json!({
        "id": "radar-demo-vericoder-trajectory-001",
        "schema_version": "vericoder.trajectory-record.v1",
        "status": "Accepted",
        "original_candidate": {
            "id": "radar-demo-shared-helper",
            "node_kind": "Function",
            "source": {
                "path": "src/lib.rs",
                "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            },
            "span": {
                "line_start": 12,
                "line_end": 20
            }
        },
        "oracle_outcome": {
            "exit_status": 0,
            "kind": "Verified",
            "promote_to_trajectory_archive": true,
            "sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "transcript": "fixtures/vericoder-transcript.txt"
        },
        "final_contract": {
            "family": "Bounds"
        },
        "index": {
            "local_record_path": "fixtures/vericoder-trajectory-record.json",
            "proof_family": "Bounds"
        }
    })
}

fn run_external_analysis(args: &[String]) -> Result<String> {
    if args.first().is_some_and(|arg| arg == "wrap-vericoder") {
        let wrap_args = args.get(1..).ok_or(changebot_core::Error::InvalidPolicy {
            field: "external_analysis.wrap_vericoder",
            reason: "missing wrap-vericoder arguments".to_owned(),
        })?;
        return run_external_analysis_wrap_vericoder(wrap_args);
    }

    let options = parse_options(args)?;
    let config_path = require_path(&options, "--config")?;
    let state_dir = require_path(&options, "--state-dir")?;
    let config: ExternalAnalysisConfigFile = read_json_file(&config_path)?;
    fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "external_analysis.state_dir",
        reason: error.to_string(),
    })?;

    let artifacts_config = external_analysis_artifacts_config(config)?;
    let report = import_external_analysis_artifacts(&artifacts_config)?;
    let input_path = state_dir.join("external-analysis-input.json");
    let report_path = state_dir.join("external-analysis-report.json");
    let mut stages = Vec::with_capacity(2);

    let input = ExternalAnalysisInputArtifact {
        command: "external-analysis".to_owned(),
        artifact_paths: artifacts_config
            .artifact_paths
            .iter()
            .map(|path| path.display().to_string())
            .collect(),
        bounds: artifacts_config.bounds,
        max_artifact_bytes: artifacts_config.max_artifact_bytes,
    };
    write_json_file(&input_path, &input)?;
    stages.push(orchestration_stage("external-analysis-input", &input_path));
    write_json_file(&report_path, &report)?;
    stages.push(orchestration_stage(
        "external-analysis-report",
        &report_path,
    ));

    let orchestration =
        external_analysis_orchestration_report(state_dir, input_path, report_path, report, stages)?;
    to_json(&orchestration)
}

fn run_external_analysis_wrap_vericoder(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let trajectory_path = require_path(&options, "--trajectory")?;
    let output_path = require_path(&options, "--output")?;
    let repository_id = require_string(&options, "--repository-id")?.to_owned();
    let trajectory_digest = require_string(&options, "--trajectory-digest")?.to_owned();
    validate_digest(
        "external_analysis.wrap_vericoder.trajectory_digest",
        &trajectory_digest,
    )?;

    let record: VericoderTrajectoryRecord = read_json_file(&trajectory_path)?;
    let artifact = vericoder_trajectory_external_analysis_artifact(
        &record,
        &trajectory_path,
        &options,
        repository_id,
        trajectory_digest,
    )?;
    artifact.validate(ExternalAnalysisBounds::conservative_default())?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "external_analysis.wrap_vericoder.output_dir",
            reason: error.to_string(),
        })?;
    }
    write_json_file(&output_path, &artifact)?;
    let report = VericoderTrajectoryWrapperReport {
        command: "external-analysis wrap-vericoder".to_owned(),
        mode: "write".to_owned(),
        status: "ok".to_owned(),
        trajectory_path: trajectory_path.display().to_string(),
        output_path: output_path.display().to_string(),
        artifact_id: artifact.artifact_id,
        observation_count: bounded_u32(artifact.observations.len())?,
        source_artifact_count: bounded_u32(artifact.source_artifacts.len())?,
    };
    if let Some(report_path) = options.path_value("--report")? {
        if let Some(parent) = report_path.parent() {
            fs::create_dir_all(parent).map_err(|error| changebot_core::Error::InvalidPolicy {
                field: "external_analysis.wrap_vericoder.report_dir",
                reason: error.to_string(),
            })?;
        }
        write_json_file(&report_path, &report)?;
    }
    to_json(&report)
}

fn vericoder_trajectory_external_analysis_artifact(
    record: &VericoderTrajectoryRecord,
    trajectory_path: &Path,
    options: &ParsedOptions<'_>,
    repository_id: String,
    trajectory_digest: String,
) -> Result<changebot_core::ExternalAnalysisArtifact> {
    validate_vericoder_trajectory_record(record)?;
    validate_non_empty_cli(
        "external_analysis.wrap_vericoder.repository_id",
        &repository_id,
    )?;
    let artifact_id = options.string_value("--artifact-id").map_or_else(
        || format!("vericoder-trajectory-{}", record.id),
        str::to_owned,
    );
    let invocation_id = options
        .string_value("--invocation-id")
        .map_or_else(|| record.id.clone(), str::to_owned);
    let backend_id = options
        .string_value("--backend-id")
        .map_or_else(|| "vericoder-mvp".to_owned(), str::to_owned);
    let profile_id = options
        .string_value("--profile-id")
        .map_or_else(|| "proof-trajectory-import".to_owned(), str::to_owned);
    let trajectory_artifact_path = options
        .string_value("--trajectory-artifact-path")
        .map_or_else(
            || vericoder_trajectory_artifact_path(record, trajectory_path),
            str::to_owned,
        );
    let file_path = options.string_value("--file-path").map_or_else(
        || record.original_candidate.source.path.clone(),
        str::to_owned,
    );
    let selected_text_digest = options.string_value("--selected-text-digest").map_or_else(
        || format!("sha256:{}", record.original_candidate.source.sha256),
        str::to_owned,
    );
    validate_digest(
        "external_analysis.wrap_vericoder.selected_text_digest",
        &selected_text_digest,
    )?;
    let source_ref = changebot_core::ExternalAnalysisArtifactRef {
        artifact_id: format!("vericoder-trajectory-{}", record.original_candidate.id),
        path: Some(trajectory_artifact_path),
        digest: trajectory_digest,
        schema_version: "vericoder.trajectory-record.v1".to_owned(),
    };
    let summary = vericoder_trajectory_summary(record);
    let observation = changebot_core::ExternalAnalysisObservation {
        observation_id: format!("{}-proof-trajectory", record.original_candidate.id),
        kind: changebot_core::ExternalAnalysisObservationKind::ProofTrajectory,
        span: Some(changebot_core::ExternalAnalysisSpan {
            repository_id,
            file_path,
            start_line: record.original_candidate.span.line_start,
            end_line: record.original_candidate.span.line_end,
            selected_text_digest,
        }),
        evidence_refs: vec![source_ref.clone()],
        confidence_ppm: vericoder_trajectory_confidence(record),
        reason_code: vericoder_trajectory_reason_code(record),
        summary,
        bounded_snippet: None,
    };
    let diagnostic = changebot_core::ExternalAnalysisDiagnostic {
        severity: changebot_core::ExternalAnalysisDiagnosticSeverity::Info,
        reason_code: "vericoder-trajectory-wrapped".to_owned(),
        message:
            "captured Vericoder trajectory record wrapped as report-only external analysis evidence"
                .to_owned(),
        evidence_ref: Some(source_ref.clone()),
    };
    Ok(changebot_core::ExternalAnalysisArtifact {
        schema_version: changebot_core::EXTERNAL_ANALYSIS_SCHEMA_V1.to_owned(),
        artifact_id,
        provenance: changebot_core::ExternalAnalysisToolProvenance {
            tool_kind: changebot_core::ExternalAnalysisToolKind::VericoderMvp,
            tool_version: options.string_value("--tool-version").map(str::to_owned),
            invocation_id,
            backend_id,
            profile_id,
            capabilities: vec![
                changebot_core::ExternalAnalysisCapability::ReadOnlyAnalysis,
                changebot_core::ExternalAnalysisCapability::ProofChecking,
                changebot_core::ExternalAnalysisCapability::StaticAnalysis,
            ],
        },
        source_artifacts: vec![source_ref.clone()],
        observations: vec![observation],
        diagnostics: vec![diagnostic],
        no_mutation: changebot_core::ExternalAnalysisNoMutationEvidence {
            status: changebot_core::ExternalAnalysisNoMutationStatus::Verified,
            evidence_refs: vec![source_ref],
            reason_code: None,
        },
    })
}

fn validate_vericoder_trajectory_record(record: &VericoderTrajectoryRecord) -> Result<()> {
    if record.schema_version != "vericoder.trajectory-record.v1" {
        return invalid_policy(
            "external_analysis.wrap_vericoder.schema_version",
            "unsupported Vericoder trajectory schema",
        );
    }
    validate_non_empty_cli("external_analysis.wrap_vericoder.id", &record.id)?;
    validate_non_empty_cli(
        "external_analysis.wrap_vericoder.original_candidate.id",
        &record.original_candidate.id,
    )?;
    validate_non_empty_cli(
        "external_analysis.wrap_vericoder.original_candidate.source.path",
        &record.original_candidate.source.path,
    )?;
    validate_digest(
        "external_analysis.wrap_vericoder.original_candidate.source.sha256",
        &format!("sha256:{}", record.original_candidate.source.sha256),
    )?;
    if record.original_candidate.span.line_start == 0
        || record.original_candidate.span.line_end < record.original_candidate.span.line_start
    {
        return invalid_policy(
            "external_analysis.wrap_vericoder.original_candidate.span",
            "span lines must be positive and ordered",
        );
    }
    validate_non_empty_cli(
        "external_analysis.wrap_vericoder.oracle_outcome.kind",
        &record.oracle_outcome.kind,
    )?;
    validate_digest(
        "external_analysis.wrap_vericoder.oracle_outcome.sha256",
        &format!("sha256:{}", record.oracle_outcome.sha256),
    )?;
    Ok(())
}

fn vericoder_trajectory_artifact_path(
    record: &VericoderTrajectoryRecord,
    trajectory_path: &Path,
) -> String {
    if let Some(index) = &record.index
        && let Some(path) = &index.local_record_path
    {
        return path.clone();
    }
    trajectory_path
        .file_name()
        .and_then(|name| name.to_str())
        .map_or_else(
            || "vericoder-trajectory-record.json".to_owned(),
            str::to_owned,
        )
}

fn vericoder_trajectory_summary(record: &VericoderTrajectoryRecord) -> String {
    let family = record
        .final_contract
        .as_ref()
        .and_then(|contract| contract.family.as_deref())
        .or_else(|| {
            record
                .index
                .as_ref()
                .and_then(|index| index.proof_family.as_deref())
        })
        .unwrap_or("unknown");
    format!(
        "Vericoder trajectory `{}` status `{}` oracle `{}` exit {} for proof family `{}`",
        record.id,
        record.status.as_deref().unwrap_or("unknown"),
        record.oracle_outcome.kind,
        record.oracle_outcome.exit_status,
        family
    )
}

fn vericoder_trajectory_confidence(record: &VericoderTrajectoryRecord) -> u32 {
    if record.status.as_deref() == Some("Accepted")
        && record.oracle_outcome.kind == "Verified"
        && record.oracle_outcome.exit_status == 0
    {
        900_000
    } else {
        600_000
    }
}

fn vericoder_trajectory_reason_code(record: &VericoderTrajectoryRecord) -> String {
    if record.oracle_outcome.kind == "Verified" && record.oracle_outcome.exit_status == 0 {
        "vericoder-proof-verified".to_owned()
    } else {
        "vericoder-proof-recorded".to_owned()
    }
}

fn validate_digest(field: &'static str, value: &str) -> Result<()> {
    validate_non_empty_cli(field, value)?;
    let digest = value.strip_prefix("sha256:").unwrap_or(value);
    if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return invalid_policy(field, "expected sha256 digest evidence");
    }
    Ok(())
}

fn external_analysis_artifacts_config(
    config: ExternalAnalysisConfigFile,
) -> Result<ExternalAnalysisArtifactsConfig> {
    let mut artifact_paths = Vec::with_capacity(config.artifact_paths.len());
    for path in config.artifact_paths {
        validate_non_empty_cli("external_analysis.artifact_path", &path)?;
        artifact_paths.push(PathBuf::from(path));
    }
    let mut artifacts_config = ExternalAnalysisArtifactsConfig::new(artifact_paths);
    artifacts_config.bounds = config
        .bounds
        .unwrap_or_else(ExternalAnalysisBounds::conservative_default);
    if let Some(max_artifact_bytes) = config.max_artifact_bytes {
        artifacts_config.max_artifact_bytes = max_artifact_bytes;
    }
    Ok(artifacts_config)
}

fn external_analysis_orchestration_report(
    state_dir: PathBuf,
    input_path: PathBuf,
    report_path: PathBuf,
    report: ExternalAnalysisArtifactsReport,
    stages: Vec<OrchestrationStageReport>,
) -> Result<ExternalAnalysisOrchestrationReport> {
    Ok(ExternalAnalysisOrchestrationReport {
        command: "external-analysis".to_owned(),
        mode: "report-only".to_owned(),
        state_dir: state_dir.display().to_string(),
        input_artifact_path: input_path.display().to_string(),
        report_artifact_path: report_path.display().to_string(),
        accepted_count: report.accepted_count,
        rejected_count: report.rejected_count,
        truncated_count: report.truncated_count,
        unsupported_count: report.unsupported_count,
        observation_count: report.observation_count,
        diagnostic_count: report.diagnostic_count,
        source_artifact_count: bounded_u32(report.source_artifact_refs.len())?,
        stage_count: bounded_u32(stages.len())?,
        stages,
    })
}

fn radar_correlation_mode(reasoning_mode: Option<ReasoningStageMode>) -> &'static str {
    match reasoning_mode {
        Some(ReasoningStageMode::DryRun) => "reasoning-dry-run",
        Some(ReasoningStageMode::Execute) => "reasoning-execute",
        None => "report-only",
    }
}

fn radar_correlation_reasoning_requests(
    command: &str,
    report: &RadarCorrelationReport,
    bounds: RunBounds,
) -> Result<ReasoningRequestsArtifact> {
    let mut requests = Vec::new();
    let max_requests = bounds.max_update_batch_size as usize;
    for (index, candidate) in report
        .correlated_candidates
        .iter()
        .take(max_requests)
        .enumerate()
    {
        requests.push(ReasoningRequestArtifact {
            effect_index: bounded_u32(index)?,
            request: radar_correlation_reasoning_request(candidate, report, bounds)?,
        });
    }
    Ok(ReasoningRequestsArtifact {
        command: command.to_owned(),
        request_count: bounded_u32(requests.len())?,
        requests,
    })
}

fn radar_correlation_reasoning_request(
    candidate: &changebot_core::RadarCorrelatedCandidate,
    report: &RadarCorrelationReport,
    bounds: RunBounds,
) -> Result<HermesRequest> {
    let context = radar_correlation_reasoning_context(candidate, report)?;
    Ok(HermesRequest {
        purpose: changebot_core::HermesPurpose::ClassifyRadarCorrelationCandidate,
        prompt: radar_correlation_reasoning_prompt(candidate),
        context,
        response_schema: radar_correlation_reasoning_response_schema(),
        max_context_bytes: bounds.max_release_note_context_bytes,
        max_attempts: bounds.max_retry_attempts,
    })
}

fn radar_correlation_reasoning_context(
    candidate: &changebot_core::RadarCorrelatedCandidate,
    report: &RadarCorrelationReport,
) -> Result<String> {
    #[derive(Serialize)]
    struct Context<'a> {
        candidate: &'a changebot_core::RadarCorrelatedCandidate,
        diagnostics: &'a [changebot_core::RadarCorrelationDiagnostic],
        counts_by_lint: &'a [changebot_core::RadarCorrelationCount],
        counts_by_group: &'a [changebot_core::RadarCorrelationCount],
        counts_by_severity: &'a [changebot_core::RadarCorrelationCount],
    }
    serde_json::to_string(&Context {
        candidate,
        diagnostics: &report.diagnostics,
        counts_by_lint: &report.counts_by_lint,
        counts_by_group: &report.counts_by_group,
        counts_by_severity: &report.counts_by_severity,
    })
    .map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "radar_correlation.reasoning_context",
        reason: error.to_string(),
    })
}

fn radar_correlation_reasoning_prompt(
    candidate: &changebot_core::RadarCorrelatedCandidate,
) -> String {
    format!(
        "Classify correlated extraction candidate `{}`. Decide whether quality-weighted duplicate evidence should be extracted now, queued as refactor work, kept separate, or escalated for human review. Use only the bounded JSON context and return the required typed JSON response.",
        candidate.candidate.cluster_id
    )
}

fn radar_correlation_reasoning_response_schema() -> String {
    "HermesResponse::RadarCorrelationClassification({candidate_id,classification,confidence_ppm,priority_reason,evidence,diagnostic_reasons,requires_human})".to_owned()
}

fn radar_correlation_artifacts_config(
    config: RadarCorrelateConfigFile,
) -> Result<RadarCorrelationArtifactsConfig> {
    validate_non_empty_cli(
        "radar_correlation.extraction_candidates_path",
        &config.extraction_candidates_path,
    )?;
    let tigerstyle_findings = radar_correlation_tigerstyle_sources(config.tigerstyle_findings)?;
    let external_analysis = radar_correlation_external_analysis_sources(config.external_analysis)?;
    let mut artifacts_config = RadarCorrelationArtifactsConfig::new(
        PathBuf::from(config.extraction_candidates_path),
        tigerstyle_findings,
    );
    artifacts_config.external_analysis = external_analysis;
    artifacts_config.external_analysis_bounds = config
        .external_analysis_bounds
        .unwrap_or_else(ExternalAnalysisBounds::conservative_default);
    artifacts_config.policy = config
        .policy
        .unwrap_or_else(RadarCorrelationPolicy::conservative_default);
    artifacts_config.bounds = config
        .bounds
        .unwrap_or_else(RadarCorrelationBounds::conservative_default);
    if let Some(max_artifact_bytes) = config.max_artifact_bytes {
        artifacts_config.max_artifact_bytes = max_artifact_bytes;
    }
    if let Some(max_dashboard_candidate_ids) = config.max_dashboard_candidate_ids {
        artifacts_config.max_dashboard_candidate_ids = max_dashboard_candidate_ids;
    }
    Ok(artifacts_config)
}

fn radar_correlation_tigerstyle_sources(
    sources: Vec<RadarCorrelateTigerstyleSourceConfig>,
) -> Result<Vec<TigerstyleFindingsArtifactSource>> {
    let mut result = Vec::with_capacity(sources.len());
    for source in sources {
        validate_non_empty_cli(
            "radar_correlation.tigerstyle.repository_id",
            &source.repository_id,
        )?;
        validate_non_empty_cli("radar_correlation.tigerstyle.path", &source.path)?;
        result.push(TigerstyleFindingsArtifactSource {
            repository_id: source.repository_id,
            path: PathBuf::from(source.path),
        });
    }
    Ok(result)
}

fn radar_correlation_external_analysis_sources(
    sources: Vec<RadarCorrelateExternalAnalysisSourceConfig>,
) -> Result<Vec<ExternalAnalysisArtifactSource>> {
    let mut result = Vec::with_capacity(sources.len());
    for source in sources {
        validate_non_empty_cli("radar_correlation.external_analysis.path", &source.path)?;
        result.push(ExternalAnalysisArtifactSource {
            path: PathBuf::from(source.path),
        });
    }
    Ok(result)
}

fn radar_correlation_overlaps_artifact(
    report: &RadarCorrelationReport,
) -> Result<RadarCorrelationOverlapsArtifact> {
    Ok(RadarCorrelationOverlapsArtifact {
        command: "radar-correlate".to_owned(),
        overlap_count: bounded_u32(report.overlaps.len())?,
        overlaps: report.overlaps.clone(),
    })
}

fn run_operator_stint(args: &[String]) -> Result<String> {
    if args.first().is_some_and(|arg| arg == "sample") {
        let sample_args = args.get(1..).ok_or(changebot_core::Error::InvalidPolicy {
            field: "argument",
            reason: "missing operator-stint sample arguments".to_owned(),
        })?;
        return run_operator_stint_sample(sample_args);
    }

    let options = parse_options(args)?;
    let is_dry_run = options.has_flag("--dry-run");
    let should_execute = options.has_flag("--execute");
    if is_dry_run == should_execute {
        return invalid_policy(
            "operator_stint.mode",
            "operator-stint requires exactly one of --dry-run or --execute",
        );
    }
    let input_path = require_path(&options, "--input")?;
    let state_dir = require_path(&options, "--state-dir")?;
    let stint: OperatorStint = read_json_file(&input_path)?;
    let bounds = OperatorBounds::conservative_default();
    stint.validate(bounds)?;
    fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "operator_stint.state_dir",
        reason: error.to_string(),
    })?;
    let operator_stint_path = state_dir.join(OPERATOR_STINT_FILE);
    let repo_resume_path = state_dir.join(REPO_RESUME_FILE);
    let verification_receipts_path = state_dir.join(VERIFICATION_RECEIPTS_FILE);
    let delegation_receipts_path = state_dir.join(DELEGATION_RECEIPTS_FILE);
    let post_run_review_path = state_dir.join(POST_RUN_REVIEW_FILE);
    write_json_file(&operator_stint_path, &stint)?;
    write_json_file(&repo_resume_path, &stint.repository)?;
    write_json_file(
        &verification_receipts_path,
        &VerificationReceiptsArtifact {
            schema_version: "changebot.verification-receipts.v1".to_owned(),
            receipts: stint.receipts.clone(),
            verified_commit: stint.verified_commit.clone(),
        },
    )?;
    write_json_file(
        &delegation_receipts_path,
        &DelegationReceiptsArtifact {
            schema_version: "changebot.delegation-receipts.v1".to_owned(),
            delegation_receipts: stint.delegation_receipts.clone(),
        },
    )?;
    let post_run_review = stint
        .post_run_review
        .clone()
        .unwrap_or_else(|| default_post_run_review_from_stint(&stint));
    post_run_review.validate(bounds)?;
    write_json_file(&post_run_review_path, &post_run_review)?;
    let report = OperatorStintArtifactsReport {
        command: "operator-stint".to_owned(),
        mode: if should_execute { "execute" } else { "dry-run" }.to_owned(),
        state_dir: state_dir.display().to_string(),
        operator_stint_path: operator_stint_path.display().to_string(),
        repo_resume_path: repo_resume_path.display().to_string(),
        verification_receipts_path: verification_receipts_path.display().to_string(),
        delegation_receipts_path: delegation_receipts_path.display().to_string(),
        post_run_review_path: post_run_review_path.display().to_string(),
        receipt_count: bounded_u32(stint.receipts.len())?,
        delegation_receipt_count: bounded_u32(stint.delegation_receipts.len())?,
    };
    to_json(&report)
}

fn run_operator_stint_sample(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let stint = operator_stint_sample_from_options(&options)?;
    stint.validate(OperatorBounds::conservative_default())?;
    if let Some(output_path) = options.path_value("--output")? {
        write_json_file(&output_path, &stint)?;
        let report = OperatorStintSampleReport {
            command: "operator-stint sample".to_owned(),
            mode: "write".to_owned(),
            output_path: Some(output_path.display().to_string()),
            sample: stint,
        };
        to_json(&report)
    } else {
        to_json(&stint)
    }
}

fn operator_stint_sample_from_options(options: &ParsedOptions<'_>) -> Result<OperatorStint> {
    let repository = RepositoryRef {
        forge: parse_forge_kind(options.string_value("--forge").unwrap_or("plain-git"))?,
        owner: options
            .string_value("--owner")
            .unwrap_or("local")
            .to_owned(),
        name: options
            .string_value("--repo-name")
            .unwrap_or("changebot")
            .to_owned(),
        default_branch: BranchName {
            value: options
                .string_value("--default-branch")
                .or_else(|| options.string_value("--branch"))
                .unwrap_or("main")
                .to_owned(),
        },
    };
    let branch = options
        .string_value("--branch")
        .unwrap_or("main")
        .to_owned();
    let head_ref = options
        .string_value("--head-ref")
        .unwrap_or("HEAD")
        .to_owned();
    let objective = options
        .string_value("--objective")
        .unwrap_or("dogfood operator stint artifacts")
        .to_owned();
    let verification_command = options
        .string_value("--verification-command")
        .unwrap_or("git status --short --branch && openspec list")
        .to_owned();
    let next_step = options
        .string_value("--next-step")
        .unwrap_or(
            "run operator-stint --input <sample.json> --state-dir <operator-state> --dry-run",
        )
        .to_owned();
    let receipt_id = "sample-verification".to_owned();
    let verification_receipt = SideEffectReceipt {
        id: receipt_id.clone(),
        kind: SideEffectKind::Verification,
        status: ReceiptStatus::Success,
        evidence: vec![changebot_core::ReceiptEvidence::CommandStatus {
            command_summary: verification_command.clone(),
            exit_code: 0,
        }],
        artifacts: Vec::new(),
        reason_code: None,
    };
    Ok(OperatorStint {
        id: options
            .string_value("--id")
            .unwrap_or("operator-stint-sample")
            .to_owned(),
        objective,
        workflow: changebot_core::WorkflowKind::CodeReview,
        repository: changebot_core::RepoResumePacket {
            repository,
            branch,
            head_ref: Some(head_ref.clone()),
            dirty_state: DirtyState::Clean,
            active_openspec_changes: Vec::new(),
            latest_dashboard_artifacts: Vec::new(),
        },
        budget: changebot_core::BudgetState {
            tool_calls_used: options.u32_value("--tool-calls-used")?.unwrap_or(1),
            max_tool_calls: options.u32_value("--max-tool-calls")?.unwrap_or(64),
            context_bytes_used: options.u32_value("--context-bytes-used")?.unwrap_or(1024),
            max_context_bytes: options.u32_value("--max-context-bytes")?.unwrap_or(65_536),
            decision: BudgetDecision::Continue,
            reason_code: None,
        },
        receipts: vec![verification_receipt.clone()],
        delegation_receipts: Vec::new(),
        verified_commit: Some(VerifiedCommitReceipt {
            status: ReceiptStatus::Success,
            commit_hash: Some(head_ref),
            pushed_remote: options.string_value("--pushed-remote").map(str::to_owned),
            pushed_ref: options.string_value("--pushed-ref").map(str::to_owned),
            verification_receipts: vec![verification_receipt],
        }),
        post_run_review: Some(PostRunReviewSummary {
            outcome: StintOutcome::Completed,
            changed_summary: "sample input generated; no repository mutation performed".to_owned(),
            verification_summary: format!(
                "sample verification placeholder: {verification_command}"
            ),
            dirty_state: DirtyState::Clean,
            commit_status: ReceiptStatus::Success,
            push_status: if options.string_value("--pushed-remote").is_some()
                && options.string_value("--pushed-ref").is_some()
            {
                ReceiptStatus::Success
            } else {
                ReceiptStatus::Pending
            },
            next_step,
            reason_code: None,
            policy_suggestions: vec![changebot_core::PolicySuggestion {
                target_scope: "operator dogfood ergonomics".to_owned(),
                rationale:
                    "sample generated by operator-stint sample to avoid hand-authored DTO JSON"
                        .to_owned(),
                supporting_receipts: vec![receipt_id],
            }],
        }),
    })
}

fn parse_forge_kind(value: &str) -> Result<ForgeKind> {
    match value {
        "github" => Ok(ForgeKind::GitHub),
        "gitlab" => Ok(ForgeKind::GitLab),
        "forgejo" => Ok(ForgeKind::Forgejo),
        "gitea" => Ok(ForgeKind::Gitea),
        "plain-git" | "plain_git" => Ok(ForgeKind::PlainGit),
        "other" => Ok(ForgeKind::Other),
        unknown => invalid_policy("--forge", format!("unsupported forge `{unknown}`")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct OperatorStintSampleReport {
    command: String,
    mode: String,
    output_path: Option<String>,
    sample: OperatorStint,
}

fn default_post_run_review_from_stint(stint: &OperatorStint) -> PostRunReviewSummary {
    let verification_success = stint.receipts.iter().any(|receipt| {
        receipt.kind == SideEffectKind::Verification && receipt.status == ReceiptStatus::Success
    });
    PostRunReviewSummary {
        outcome: if verification_success {
            StintOutcome::Completed
        } else {
            StintOutcome::Checkpointed
        },
        changed_summary: "operator stint artifacts persisted".to_owned(),
        verification_summary: if verification_success {
            "at least one successful verification receipt was present".to_owned()
        } else {
            "no successful verification receipt was present".to_owned()
        },
        dirty_state: stint.repository.dirty_state,
        commit_status: stint
            .verified_commit
            .as_ref()
            .map_or(ReceiptStatus::Pending, |receipt| receipt.status),
        push_status: if stint
            .verified_commit
            .as_ref()
            .is_some_and(|receipt| receipt.pushed_remote.is_some() && receipt.pushed_ref.is_some())
        {
            ReceiptStatus::Success
        } else {
            ReceiptStatus::Pending
        },
        next_step: "inspect operator status because persisted receipts are now available"
            .to_owned(),
        reason_code: None,
        policy_suggestions: Vec::new(),
    }
}

fn run_review_schedule(args: &[String]) -> Result<String> {
    if args.first().is_some_and(|arg| arg == "summarize") {
        let summarize_args = args.get(1..).ok_or(changebot_core::Error::InvalidPolicy {
            field: "argument",
            reason: "missing review-schedule summarize arguments".to_owned(),
        })?;
        return run_review_schedule_summarize(summarize_args);
    }
    if args.first().is_some_and(|arg| arg == "status") {
        let status_args = args.get(1..).ok_or(changebot_core::Error::InvalidPolicy {
            field: "argument",
            reason: "missing review-schedule status arguments".to_owned(),
        })?;
        return run_review_schedule_status(status_args);
    }

    match run_review_schedule_invocation(args) {
        Ok(output) => Ok(output),
        Err(error) => {
            write_review_schedule_pre_run_failure_if_possible(args, &error);
            Err(error)
        }
    }
}

fn run_review_schedule_invocation(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let is_dry_run = options.has_flag("--dry-run");
    let should_execute = options.has_flag("--execute");
    match (is_dry_run, should_execute) {
        (true, true) | (false, false) => {
            return invalid_policy(
                "review_schedule.mode",
                "review-schedule requires exactly one of --dry-run or --execute",
            );
        }
        _ => {}
    }
    let state_dir = require_path(&options, "--state-dir")?;
    let config_path = require_path(&options, "--config")?;
    let config: OperatorConfig = read_json_file(&config_path)?;
    validate_operator_config(&config)?;
    if !config.schedule.enabled {
        return invalid_policy(
            "schedule.enabled",
            "review schedule must be enabled explicitly",
        );
    }
    fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "--state-dir",
        reason: error.to_string(),
    })?;
    let pre_run_failure_path = state_dir.join(REVIEW_SCHEDULE_PRE_RUN_FAILURE_FILE);
    let _ = fs::remove_file(&pre_run_failure_path);
    let lock_path = state_dir.join("review-schedule.lock");
    let _lock = ReviewScheduleLock::acquire(&lock_path)?;
    let runs_dir = state_dir.join("runs");
    fs::create_dir_all(&runs_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "review_schedule.runs_dir",
        reason: error.to_string(),
    })?;

    let publish_mode = parse_review_publish_stage_mode(&options)?;
    let hermes_mode = parse_reasoning_stage_mode(&options)?;
    let observed = observed_at_unix_ms(&options)?;
    let entries = scheduled_review_entries(&config, should_execute)?;
    let mut reports = Vec::new();
    let max_runs = config.schedule.max_runs_per_invocation as usize;
    let mut skipped = 0usize;
    for (index, entry) in entries.iter().enumerate() {
        if reports.len() >= max_runs {
            skipped = skipped.saturating_add(1);
            continue;
        }
        let run_dir = runs_dir.join(scheduled_run_dir_name(index, entry)?);
        fs::create_dir_all(&run_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "review_schedule.run_dir",
            reason: error.to_string(),
        })?;
        let report = if is_dry_run {
            let planned = ReviewScheduleRunReport {
                provider: entry.repository.provider,
                repository: scheduled_repository_ref(entry),
                change_request_id: entry.change_request_id.clone(),
                reasoning_cli: scheduled_reasoning_cli_name(&config, entry)?,
                state_dir: run_dir.display().to_string(),
                status: "planned".to_owned(),
                failure_code: None,
                review_report_path: None,
                review_dashboard_path: None,
                error: None,
            };
            let path = run_dir.join("review-schedule-item.json");
            write_json_file(&path, &planned)?;
            planned
        } else {
            run_scheduled_review_entry(
                &config,
                entry,
                &run_dir,
                observed,
                hermes_mode,
                publish_mode,
            )
        };
        reports.push(report);
    }
    let removed_run_dirs =
        apply_review_schedule_retention(&runs_dir, config.schedule.retention_run_count)?;
    let failed_count = reports
        .iter()
        .filter(|report| report.status == "failed")
        .count();
    let mode = if is_dry_run { "dry-run" } else { "execute" };
    let report_path = state_dir.join("review-schedule-report.json");
    let rollup_report_path = state_dir.join("review-schedule-rollup.json");
    let index_report_path = state_dir.join("review-schedule-index.json");
    let skipped_count = bounded_u32(skipped)?;
    let rollup_report =
        review_schedule_rollup_report(mode, &state_dir, &report_path, skipped_count, &reports)?;
    let report = ReviewScheduleReport {
        command: "review-schedule".to_owned(),
        mode: mode.to_owned(),
        state_dir: state_dir.display().to_string(),
        lock_path: lock_path.display().to_string(),
        run_count: bounded_u32(reports.len())?,
        planned_count: bounded_u32(
            reports
                .iter()
                .filter(|report| report.status == "planned")
                .count(),
        )?,
        failed_count: bounded_u32(failed_count)?,
        skipped_count,
        failure_code_counts: review_schedule_failure_code_counts(&reports)?,
        rollup_report_path: rollup_report_path.display().to_string(),
        index_report_path: index_report_path.display().to_string(),
        removed_run_dirs,
        runs: reports,
    };
    write_json_file(&report_path, &report)?;
    write_json_file(&rollup_report_path, &rollup_report)?;
    let index_report = review_schedule_index_report(
        &state_dir,
        &index_report_path,
        &report_path,
        &rollup_report_path,
        config.schedule.retention_run_count,
    )?;
    write_json_file(&index_report_path, &index_report)?;
    to_json(&report)
}

fn write_review_schedule_pre_run_failure_if_possible(
    args: &[String],
    error: &changebot_core::Error,
) {
    let Ok(options) = parse_options(args) else {
        return;
    };
    let Ok(Some(state_dir)) = options.path_value("--state-dir") else {
        return;
    };
    if fs::create_dir_all(&state_dir).is_err() {
        return;
    }
    let report = review_schedule_pre_run_failure_report(&state_dir, error);
    let path = state_dir.join(REVIEW_SCHEDULE_PRE_RUN_FAILURE_FILE);
    let _ = write_json_file(&path, &report);
}

fn review_schedule_pre_run_failure_report(
    state_dir: &Path,
    error: &changebot_core::Error,
) -> ReviewSchedulePreRunFailureReport {
    ReviewSchedulePreRunFailureReport {
        command: "review-schedule".to_owned(),
        status: "failed".to_owned(),
        health: "alert".to_owned(),
        state_dir: state_dir.display().to_string(),
        failure_code: review_schedule_pre_run_failure_code(error),
        error: error.to_string(),
    }
}

fn review_schedule_pre_run_failure_code(
    error: &changebot_core::Error,
) -> ReviewScheduleFailureCode {
    match error {
        changebot_core::Error::InvalidPolicy { field, reason } => {
            review_schedule_invalid_policy_failure_code(field, reason, false)
        }
        changebot_core::Error::CapabilityMismatch { .. } => ReviewScheduleFailureCode::ConfigError,
        changebot_core::Error::InvalidBound { .. }
        | changebot_core::Error::BoundExceeded { .. } => ReviewScheduleFailureCode::ConfigError,
    }
}

fn run_review_schedule_status(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let state_dir = require_path(&options, "--state-dir")?;
    let format = options.string_value("--format").unwrap_or("json");
    let fail_on_selectors = review_schedule_fail_on_selectors_for_summary(&options)?;
    let operator_state_dir = options
        .path_value("--operator-state-dir")?
        .unwrap_or_else(|| state_dir.clone());
    let operator_status = operator_status_summary(&operator_state_dir)?;
    let status = match review_schedule_summary_report(&state_dir) {
        Ok(summary) => {
            review_schedule_status_report(&summary, &fail_on_selectors, operator_status.clone())?
        }
        Err(summary_error) => review_schedule_pre_run_failure_status_report(
            &state_dir,
            &fail_on_selectors,
            operator_status.clone(),
        )
        .or_else(|_pre_run_error| {
            review_schedule_operator_only_status_report(
                &state_dir,
                &fail_on_selectors,
                operator_status.clone(),
            )
        })
        .map_err(|_operator_only_error| summary_error)?,
    };
    fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "review_schedule.status.state_dir",
        reason: error.to_string(),
    })?;
    let last_status = review_schedule_last_status_report(&status, &fail_on_selectors)?;
    let last_status_path = state_dir.join(REVIEW_SCHEDULE_LAST_STATUS_FILE);
    write_json_file(&last_status_path, &last_status)?;
    enforce_review_schedule_status_fail_on(&status, &fail_on_selectors)?;
    match format {
        "json" => to_json(&status),
        "text" => Ok(review_schedule_status_text(&status)),
        _ => invalid_policy(
            "review_schedule.status.format",
            "format must be json or text",
        ),
    }
}

fn review_schedule_last_status_report(
    status: &ReviewScheduleStatusReport,
    selectors: &[ReviewScheduleFailOnSelector],
) -> Result<ReviewScheduleLastStatusReport> {
    let fail_on_selectors = review_schedule_fail_on_selector_names(selectors);
    let matched_selectors = review_schedule_status_matched_selector_names(status, selectors);
    Ok(ReviewScheduleLastStatusReport {
        command: "review-schedule last-status".to_owned(),
        state_dir: status.state_dir.clone(),
        health: status.health.clone(),
        alerting: status.alerting,
        mode: status.mode.clone(),
        fail_on_selector_count: bounded_u32(fail_on_selectors.len())?,
        matched_selector_count: bounded_u32(matched_selectors.len())?,
        fail_on_selectors,
        matched_selectors,
        run_count: status.run_count,
        failed_count: status.failed_count,
        pre_run_failure_count: status.pre_run_failure_count,
        failure_code_counts: status.failure_code_counts.clone(),
        latest_schedule_report_path: status.latest_schedule_report_path.clone(),
        latest_rollup_report_path: status.latest_rollup_report_path.clone(),
        operator_status: status.operator_status.clone(),
    })
}

fn review_schedule_fail_on_selector_names(
    selectors: &[ReviewScheduleFailOnSelector],
) -> Vec<String> {
    selectors
        .iter()
        .map(|selector| review_schedule_fail_on_selector_name(*selector).to_owned())
        .collect()
}

fn review_schedule_status_matched_selector_names(
    status: &ReviewScheduleStatusReport,
    selectors: &[ReviewScheduleFailOnSelector],
) -> Vec<String> {
    selectors
        .iter()
        .filter(|selector| review_schedule_status_selector_matches(status, **selector))
        .map(|selector| review_schedule_fail_on_selector_name(*selector).to_owned())
        .collect()
}

fn review_schedule_status_selector_matches(
    status: &ReviewScheduleStatusReport,
    selector: ReviewScheduleFailOnSelector,
) -> bool {
    match selector {
        ReviewScheduleFailOnSelector::Failed => status.failed_count > 0,
        ReviewScheduleFailOnSelector::PreRunFailure => status.pre_run_failure_count > 0,
        ReviewScheduleFailOnSelector::MissingReceipts => status.operator_status.missing_receipts,
        ReviewScheduleFailOnSelector::UnverifiedDelegatedWork => {
            status.operator_status.unverified_delegated_work
        }
        ReviewScheduleFailOnSelector::DirtyAfterMutation => {
            status.operator_status.dirty_after_mutation
        }
        ReviewScheduleFailOnSelector::BudgetExceededMutationAttempt => {
            status.operator_status.budget_exceeded_mutation_attempt
        }
        ReviewScheduleFailOnSelector::FailureCode(failure_code) => status
            .failure_code_counts
            .iter()
            .any(|count| count.failure_code == failure_code && count.count > 0),
    }
}

fn enforce_review_schedule_status_fail_on(
    status: &ReviewScheduleStatusReport,
    selectors: &[ReviewScheduleFailOnSelector],
) -> Result<()> {
    if status.alerting && !selectors.is_empty() {
        return invalid_policy(
            "review_schedule.status.fail_on",
            "review schedule status matched fail-on selector",
        );
    }
    Ok(())
}

fn review_schedule_status_report(
    summary: &ReviewScheduleSummaryReport,
    fail_on_selectors: &[ReviewScheduleFailOnSelector],
    operator_status: OperatorStatusSummary,
) -> Result<ReviewScheduleStatusReport> {
    let mut status = ReviewScheduleStatusReport {
        command: "review-schedule status".to_owned(),
        state_dir: summary.state_dir.clone(),
        health: String::new(),
        alerting: false,
        fail_on_selector_count: bounded_u32(fail_on_selectors.len())?,
        latest_schedule_report_path: summary.latest_schedule_report_path.clone(),
        latest_rollup_report_path: summary.latest_rollup_report_path.clone(),
        mode: summary.mode.clone(),
        run_count: summary.run_count,
        planned_count: summary.planned_count,
        ok_count: summary.ok_count,
        failed_count: summary.failed_count,
        skipped_count: summary.skipped_count,
        pre_run_failure_count: 0,
        failure_code_counts: summary.failure_code_counts.clone(),
        dashboard_count: summary.dashboard_count,
        finding_count: summary.finding_count,
        posted_comment_count: summary.posted_comment_count,
        total_anchor_count: summary.total_anchor_count,
        operator_status,
    };
    status.alerting = fail_on_selectors
        .iter()
        .any(|selector| review_schedule_status_selector_matches(&status, *selector));
    status.health = review_schedule_status_health(summary, status.alerting);
    Ok(status)
}

fn review_schedule_status_health(summary: &ReviewScheduleSummaryReport, alerting: bool) -> String {
    if alerting {
        return "alert".to_owned();
    }
    if summary.failed_count > 0 || !summary.failure_code_counts.is_empty() {
        return "degraded".to_owned();
    }
    "ok".to_owned()
}

fn review_schedule_pre_run_failure_status_report(
    state_dir: &Path,
    fail_on_selectors: &[ReviewScheduleFailOnSelector],
    operator_status: OperatorStatusSummary,
) -> Result<ReviewScheduleStatusReport> {
    let path = state_dir.join(REVIEW_SCHEDULE_PRE_RUN_FAILURE_FILE);
    let failure: ReviewSchedulePreRunFailureReport = read_json_file(&path)?;
    let counts = vec![ReviewScheduleFailureCodeCount {
        failure_code: failure.failure_code,
        count: 1,
    }];
    let is_selected = fail_on_selectors.iter().any(|selector| match selector {
        ReviewScheduleFailOnSelector::Failed | ReviewScheduleFailOnSelector::PreRunFailure => true,
        ReviewScheduleFailOnSelector::MissingReceipts
        | ReviewScheduleFailOnSelector::UnverifiedDelegatedWork
        | ReviewScheduleFailOnSelector::DirtyAfterMutation
        | ReviewScheduleFailOnSelector::BudgetExceededMutationAttempt => false,
        ReviewScheduleFailOnSelector::FailureCode(code) => *code == failure.failure_code,
    });
    Ok(ReviewScheduleStatusReport {
        command: "review-schedule status".to_owned(),
        state_dir: failure.state_dir,
        health: "alert".to_owned(),
        alerting: is_selected || fail_on_selectors.is_empty(),
        fail_on_selector_count: bounded_u32(fail_on_selectors.len())?,
        latest_schedule_report_path: path.display().to_string(),
        latest_rollup_report_path: String::new(),
        mode: "pre-run-failure".to_owned(),
        run_count: 0,
        planned_count: 0,
        ok_count: 0,
        failed_count: 1,
        skipped_count: 0,
        pre_run_failure_count: 1,
        failure_code_counts: counts,
        dashboard_count: 0,
        finding_count: 0,
        posted_comment_count: 0,
        total_anchor_count: 0,
        operator_status,
    })
}

fn review_schedule_operator_only_status_report(
    state_dir: &Path,
    fail_on_selectors: &[ReviewScheduleFailOnSelector],
    operator_status: OperatorStatusSummary,
) -> Result<ReviewScheduleStatusReport> {
    let mut status = ReviewScheduleStatusReport {
        command: "review-schedule status".to_owned(),
        state_dir: state_dir.display().to_string(),
        health: String::new(),
        alerting: false,
        fail_on_selector_count: bounded_u32(fail_on_selectors.len())?,
        latest_schedule_report_path: String::new(),
        latest_rollup_report_path: String::new(),
        mode: "operator-only".to_owned(),
        run_count: 0,
        planned_count: 0,
        ok_count: 0,
        failed_count: 0,
        skipped_count: 0,
        pre_run_failure_count: 0,
        failure_code_counts: Vec::new(),
        dashboard_count: 0,
        finding_count: 0,
        posted_comment_count: 0,
        total_anchor_count: 0,
        operator_status,
    };
    status.alerting = fail_on_selectors
        .iter()
        .any(|selector| review_schedule_status_selector_matches(&status, *selector));
    status.health = review_schedule_operator_only_status_health(&status);
    Ok(status)
}

fn review_schedule_operator_only_status_health(status: &ReviewScheduleStatusReport) -> String {
    if status.alerting {
        return "alert".to_owned();
    }
    if status.operator_status.missing_receipts
        || status.operator_status.unverified_delegated_work
        || status.operator_status.dirty_after_mutation
        || status.operator_status.budget_exceeded_mutation_attempt
        || status.operator_status.verification_status != "success"
    {
        return "degraded".to_owned();
    }
    "ok".to_owned()
}

fn review_schedule_status_text(status: &ReviewScheduleStatusReport) -> String {
    format!(
        "review-schedule status: health={health} alerting={alerting} runs={runs} ok={ok} failed={failed} planned={planned} skipped={skipped} pre_run_failures={pre_run_failures} failure_codes={failure_codes} dashboards={dashboards} findings={findings} comments={comments} anchors={anchors} dirty_state={dirty_state} verification={verification} commit={commit} push={push} next_step={next_step} latest_rollup={rollup}\n",
        health = status.health,
        alerting = status.alerting,
        runs = status.run_count,
        ok = status.ok_count,
        failed = status.failed_count,
        planned = status.planned_count,
        skipped = status.skipped_count,
        pre_run_failures = status.pre_run_failure_count,
        failure_codes = status.failure_code_counts.len(),
        dashboards = status.dashboard_count,
        findings = status.finding_count,
        comments = status.posted_comment_count,
        anchors = status.total_anchor_count,
        dirty_state = status.operator_status.dirty_state,
        verification = status.operator_status.verification_status,
        commit = status.operator_status.commit_status,
        push = status.operator_status.push_status,
        next_step = status.operator_status.next_step,
        rollup = status.latest_rollup_report_path,
    )
}

fn run_review_schedule_summarize(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let state_dir = require_path(&options, "--state-dir")?;
    let format = options.string_value("--format").unwrap_or("json");
    let fail_on_selectors = review_schedule_fail_on_selectors_for_summary(&options)?;
    let summary = review_schedule_summary_report(&state_dir)?;
    enforce_review_schedule_fail_on_selectors(&summary, &fail_on_selectors)?;
    match format {
        "json" => to_json(&summary),
        "text" => Ok(review_schedule_summary_text(&summary)),
        _ => invalid_policy(
            "review_schedule.summarize.format",
            "format must be json or text",
        ),
    }
}

fn review_schedule_summary_report(state_dir: &Path) -> Result<ReviewScheduleSummaryReport> {
    let index_path = state_dir.join("review-schedule-index.json");
    let index: ReviewScheduleIndexReport = read_json_file(&index_path)?;
    let rollup_path = PathBuf::from(&index.latest_rollup_report_path);
    let rollup: ReviewScheduleRollupReport = read_json_file(&rollup_path)?;
    Ok(ReviewScheduleSummaryReport {
        command: "review-schedule summarize".to_owned(),
        state_dir: state_dir.display().to_string(),
        latest_schedule_report_path: index.latest_schedule_report_path,
        latest_rollup_report_path: index.latest_rollup_report_path,
        retained_rollup_count: bounded_u32(index.retained_rollups.len())?,
        mode: rollup.mode,
        run_count: rollup.run_count,
        planned_count: rollup.planned_count,
        ok_count: rollup.ok_count,
        failed_count: rollup.failed_count,
        skipped_count: rollup.skipped_count,
        failure_code_counts: rollup.failure_code_counts,
        dashboard_count: rollup.dashboard_count,
        finding_count: rollup.finding_count,
        effect_count: rollup.effect_count,
        escalation_note_count: rollup.escalation_note_count,
        escalation_reason_code_counts: rollup.escalation_reason_code_counts,
        total_anchor_count: rollup.total_anchor_count,
        left_anchor_count: rollup.left_anchor_count,
        right_anchor_count: rollup.right_anchor_count,
        files_with_anchors: rollup.files_with_anchors,
        posted_comment_count: rollup.posted_comment_count,
        routing_reason_code_counts: rollup.routing_reason_code_counts,
    })
}

fn review_schedule_summary_text(summary: &ReviewScheduleSummaryReport) -> String {
    format!(
        "review-schedule {mode}: runs={runs} ok={ok} failed={failed} planned={planned} skipped={skipped} failure_codes={failure_codes} dashboards={dashboards} findings={findings} escalations={escalations} comments={comments} anchors={anchors} latest_rollup={rollup}\n",
        mode = summary.mode,
        runs = summary.run_count,
        ok = summary.ok_count,
        failed = summary.failed_count,
        planned = summary.planned_count,
        skipped = summary.skipped_count,
        failure_codes = summary.failure_code_counts.len(),
        dashboards = summary.dashboard_count,
        findings = summary.finding_count,
        escalations = summary.escalation_note_count,
        comments = summary.posted_comment_count,
        anchors = summary.total_anchor_count,
        rollup = summary.latest_rollup_report_path,
    )
}

fn operator_status_summary(state_dir: &Path) -> Result<OperatorStatusSummary> {
    let stint_path = state_dir.join(OPERATOR_STINT_FILE);
    if !stint_path.exists() {
        return Ok(OperatorStatusSummary {
            active_openspec_queue: Vec::new(),
            dirty_state: "unknown".to_owned(),
            verification_status: "missing".to_owned(),
            commit_status: "missing".to_owned(),
            push_status: "missing".to_owned(),
            missing_receipts: true,
            unverified_delegated_work: false,
            dirty_after_mutation: false,
            budget_exceeded_mutation_attempt: false,
            next_step:
                "write operator stint receipts because status has no persisted operator-stint.json"
                    .to_owned(),
        });
    }
    let stint: OperatorStint = read_json_file(&stint_path)?;
    stint.validate(OperatorBounds::conservative_default())?;
    let active_openspec_queue = stint
        .repository
        .active_openspec_changes
        .iter()
        .map(|change| {
            format!(
                "{}:{}/{}",
                change.name,
                change.done_tasks,
                change.total_tasks()
            )
        })
        .collect();
    let verification_success = stint.receipts.iter().any(|receipt| {
        receipt.kind == SideEffectKind::Verification && receipt.status == ReceiptStatus::Success
    });
    let mut mutation_attempted = stint.receipts.iter().any(|receipt| {
        matches!(
            receipt.kind,
            SideEffectKind::ArtifactWrite
                | SideEffectKind::GitCommit
                | SideEffectKind::GitPush
                | SideEffectKind::ForgePublication
        )
    });
    if stint.verified_commit.is_some() {
        mutation_attempted = true;
    }
    let unverified_delegated_work = stint.delegation_receipts.iter().any(|receipt| {
        receipt.declared_receipt.status == ReceiptStatus::Success
            && receipt.parent_verification != ParentVerificationStatus::Verified
    });
    let budget_exceeded_mutation_attempt =
        mutation_attempted && stint.budget.decision == BudgetDecision::Blocked;
    let missing_receipts = stint.receipts.is_empty() && stint.delegation_receipts.is_empty();
    let dirty_after_mutation =
        mutation_attempted && stint.repository.dirty_state == DirtyState::Dirty;
    let commit_status = stint
        .verified_commit
        .as_ref()
        .map_or(ReceiptStatus::Pending, |receipt| receipt.status);
    let push_status = if stint
        .verified_commit
        .as_ref()
        .is_some_and(|receipt| receipt.pushed_remote.is_some() && receipt.pushed_ref.is_some())
    {
        ReceiptStatus::Success
    } else {
        ReceiptStatus::Pending
    };
    let next_step = if missing_receipts {
        "write verification receipts because no side-effect receipts were persisted"
    } else if unverified_delegated_work {
        "verify delegated work in the parent run because worker success is not parent-checked"
    } else if dirty_after_mutation {
        "clean or commit the worktree because mutation left dirty state"
    } else if budget_exceeded_mutation_attempt {
        "checkpoint before more mutation because budget policy is blocked"
    } else if !verification_success {
        "run verification because no successful verification receipt exists"
    } else if stint.repository.active_openspec_changes.is_empty() {
        "select the next OpenSpec change because operator receipts are healthy and no active queue exists"
    } else {
        "continue the active OpenSpec queue because operator receipts are healthy"
    };
    Ok(OperatorStatusSummary {
        active_openspec_queue,
        dirty_state: dirty_state_name(stint.repository.dirty_state).to_owned(),
        verification_status: if verification_success {
            "success"
        } else {
            "pending"
        }
        .to_owned(),
        commit_status: receipt_status_name(commit_status).to_owned(),
        push_status: receipt_status_name(push_status).to_owned(),
        missing_receipts,
        unverified_delegated_work,
        dirty_after_mutation,
        budget_exceeded_mutation_attempt,
        next_step: next_step.to_owned(),
    })
}

fn dirty_state_name(state: DirtyState) -> &'static str {
    match state {
        DirtyState::Clean => "clean",
        DirtyState::Dirty => "dirty",
        DirtyState::Unknown => "unknown",
    }
}

fn receipt_status_name(status: ReceiptStatus) -> &'static str {
    match status {
        ReceiptStatus::Pending => "pending",
        ReceiptStatus::Success => "success",
        ReceiptStatus::Failed => "failed",
    }
}

fn review_schedule_fail_on_selectors_for_summary(
    options: &ParsedOptions<'_>,
) -> Result<Vec<ReviewScheduleFailOnSelector>> {
    let cli_selectors = parse_review_schedule_fail_on_selectors(options)?;
    if !cli_selectors.is_empty() || options.has_pair("--fail-on") {
        return Ok(cli_selectors);
    }
    let Some(config_path) = options.path_value("--config")? else {
        return Ok(Vec::new());
    };
    let config: OperatorConfig = read_json_file(&config_path)?;
    validate_operator_config(&config)?;
    configured_review_schedule_fail_on_selectors(&config)
}

fn configured_review_schedule_fail_on_selectors(
    config: &OperatorConfig,
) -> Result<Vec<ReviewScheduleFailOnSelector>> {
    let mut selectors = Vec::new();
    for raw_selector in &config.schedule.summary_fail_on {
        push_review_schedule_fail_on_selector(
            &mut selectors,
            "schedule.summary_fail_on",
            raw_selector,
        )?;
    }
    for repository in &config.schedule.repositories {
        for raw_selector in &repository.summary_fail_on {
            push_review_schedule_fail_on_selector(
                &mut selectors,
                "schedule.repositories.summary_fail_on",
                raw_selector,
            )?;
        }
    }
    Ok(selectors)
}

fn parse_review_schedule_fail_on_selectors(
    options: &ParsedOptions<'_>,
) -> Result<Vec<ReviewScheduleFailOnSelector>> {
    let Some(raw_selectors) = options.string_value("--fail-on") else {
        return Ok(Vec::new());
    };
    if raw_selectors.is_empty() {
        return invalid_policy(
            "review_schedule.summarize.fail_on",
            "fail-on selector must not be empty",
        );
    }
    let mut selectors = Vec::new();
    for raw_selector in raw_selectors.split(',') {
        push_review_schedule_fail_on_selector(
            &mut selectors,
            "review_schedule.summarize.fail_on",
            raw_selector,
        )?;
    }
    Ok(selectors)
}

fn push_review_schedule_fail_on_selector(
    selectors: &mut Vec<ReviewScheduleFailOnSelector>,
    field: &'static str,
    raw_selector: &str,
) -> Result<()> {
    let selector = parse_review_schedule_fail_on_selector(raw_selector, field)?;
    if !selectors.contains(&selector) {
        selectors.push(selector);
    }
    if selectors.len() > MAX_REVIEW_SCHEDULE_FAIL_ON_SELECTORS {
        return Err(changebot_core::Error::BoundExceeded {
            field: "review_schedule.summarize.fail_on_count",
            actual: bounded_u32(selectors.len())?,
            max: bounded_u32(MAX_REVIEW_SCHEDULE_FAIL_ON_SELECTORS)?,
        });
    }
    Ok(())
}

fn parse_review_schedule_fail_on_selector(
    raw_selector: &str,
    field: &'static str,
) -> Result<ReviewScheduleFailOnSelector> {
    match raw_selector {
        "failed" => Ok(ReviewScheduleFailOnSelector::Failed),
        "pre_run_failure" => Ok(ReviewScheduleFailOnSelector::PreRunFailure),
        "missing_receipts" => Ok(ReviewScheduleFailOnSelector::MissingReceipts),
        "unverified_delegated_work" => Ok(ReviewScheduleFailOnSelector::UnverifiedDelegatedWork),
        "dirty_after_mutation" => Ok(ReviewScheduleFailOnSelector::DirtyAfterMutation),
        "budget_exceeded_mutation_attempt" | "budget_exceeded_mutation_attempts" => {
            Ok(ReviewScheduleFailOnSelector::BudgetExceededMutationAttempt)
        }
        "config_error" => Ok(ReviewScheduleFailOnSelector::FailureCode(
            ReviewScheduleFailureCode::ConfigError,
        )),
        "lock_contention" => Ok(ReviewScheduleFailOnSelector::FailureCode(
            ReviewScheduleFailureCode::LockContention,
        )),
        "provider_failure" => Ok(ReviewScheduleFailOnSelector::FailureCode(
            ReviewScheduleFailureCode::ProviderFailure,
        )),
        "child_review_failure" => Ok(ReviewScheduleFailOnSelector::FailureCode(
            ReviewScheduleFailureCode::ChildReviewFailure,
        )),
        "other" => Ok(ReviewScheduleFailOnSelector::FailureCode(
            ReviewScheduleFailureCode::Other,
        )),
        _ => invalid_policy(
            field,
            format!("unsupported fail-on selector `{raw_selector}`"),
        ),
    }
}

fn enforce_review_schedule_fail_on_selectors(
    summary: &ReviewScheduleSummaryReport,
    selectors: &[ReviewScheduleFailOnSelector],
) -> Result<()> {
    for selector in selectors {
        if review_schedule_fail_on_selector_matches(summary, *selector) {
            return invalid_policy(
                "review_schedule.summarize.fail_on",
                format!(
                    "review schedule summary matched fail-on selector `{}`",
                    review_schedule_fail_on_selector_name(*selector)
                ),
            );
        }
    }
    Ok(())
}

fn review_schedule_fail_on_selector_matches(
    summary: &ReviewScheduleSummaryReport,
    selector: ReviewScheduleFailOnSelector,
) -> bool {
    match selector {
        ReviewScheduleFailOnSelector::Failed => summary.failed_count > 0,
        ReviewScheduleFailOnSelector::PreRunFailure
        | ReviewScheduleFailOnSelector::MissingReceipts
        | ReviewScheduleFailOnSelector::UnverifiedDelegatedWork
        | ReviewScheduleFailOnSelector::DirtyAfterMutation
        | ReviewScheduleFailOnSelector::BudgetExceededMutationAttempt => false,
        ReviewScheduleFailOnSelector::FailureCode(failure_code) => summary
            .failure_code_counts
            .iter()
            .any(|count| count.failure_code == failure_code && count.count > 0),
    }
}

fn review_schedule_fail_on_selector_name(selector: ReviewScheduleFailOnSelector) -> &'static str {
    match selector {
        ReviewScheduleFailOnSelector::Failed => "failed",
        ReviewScheduleFailOnSelector::PreRunFailure => "pre_run_failure",
        ReviewScheduleFailOnSelector::MissingReceipts => "missing_receipts",
        ReviewScheduleFailOnSelector::UnverifiedDelegatedWork => "unverified_delegated_work",
        ReviewScheduleFailOnSelector::DirtyAfterMutation => "dirty_after_mutation",
        ReviewScheduleFailOnSelector::BudgetExceededMutationAttempt => {
            "budget_exceeded_mutation_attempt"
        }
        ReviewScheduleFailOnSelector::FailureCode(failure_code) => {
            review_schedule_failure_code_name(failure_code)
        }
    }
}

fn review_schedule_failure_code_name(failure_code: ReviewScheduleFailureCode) -> &'static str {
    match failure_code {
        ReviewScheduleFailureCode::ConfigError => "config_error",
        ReviewScheduleFailureCode::LockContention => "lock_contention",
        ReviewScheduleFailureCode::ProviderFailure => "provider_failure",
        ReviewScheduleFailureCode::ChildReviewFailure => "child_review_failure",
        ReviewScheduleFailureCode::Other => "other",
    }
}

struct ReviewScheduleLock {
    path: PathBuf,
}

impl ReviewScheduleLock {
    fn acquire(path: &Path) -> Result<Self> {
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(_file) => {
                fs::write(path, format!("pid={}\n", std::process::id())).map_err(|error| {
                    changebot_core::Error::InvalidPolicy {
                        field: "review_schedule.lock",
                        reason: error.to_string(),
                    }
                })?;
                Ok(Self {
                    path: path.to_path_buf(),
                })
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => invalid_policy(
                "review_schedule.lock",
                "another scheduled review run is already active",
            ),
            Err(error) => Err(changebot_core::Error::InvalidPolicy {
                field: "review_schedule.lock",
                reason: error.to_string(),
            }),
        }
    }
}

impl Drop for ReviewScheduleLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[derive(Debug, Clone)]
struct ScheduledReviewEntry<'a> {
    repository: &'a ScheduledReviewRepository,
    provider_config: &'a ForgejoPublicationConfig,
    change_request_id: String,
}

fn scheduled_review_entries(
    config: &OperatorConfig,
    include_discovery: bool,
) -> Result<Vec<ScheduledReviewEntry<'_>>> {
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();
    for repository in &config.schedule.repositories {
        let provider_config = scheduled_provider_config(repository)?;
        for change_request_id in &repository.change_requests {
            validate_non_empty_cli("schedule.change_requests", change_request_id)?;
            push_scheduled_review_entry(
                config,
                repository,
                provider_config,
                change_request_id.clone(),
                &mut entries,
                &mut seen,
            )?;
        }
        if include_discovery && repository.discover_open_change_requests {
            for change_request_id in
                discover_scheduled_change_request_ids(config, repository, provider_config)?
            {
                push_scheduled_review_entry(
                    config,
                    repository,
                    provider_config,
                    change_request_id,
                    &mut entries,
                    &mut seen,
                )?;
            }
        }
    }
    Ok(entries)
}

fn push_scheduled_review_entry<'a>(
    config: &OperatorConfig,
    repository: &'a ScheduledReviewRepository,
    provider_config: &'a ForgejoPublicationConfig,
    change_request_id: String,
    entries: &mut Vec<ScheduledReviewEntry<'a>>,
    seen: &mut BTreeSet<String>,
) -> Result<()> {
    validate_non_empty_cli("schedule.change_requests", &change_request_id)?;
    let key = format!(
        "{:?}:{}/{}:{}",
        repository.provider, provider_config.owner, provider_config.repository, change_request_id
    );
    if !seen.insert(key) {
        return Ok(());
    }
    if entries.len() >= config.bounds.max_queued_change_requests as usize {
        return Err(changebot_core::Error::BoundExceeded {
            field: "schedule.change_requests",
            actual: bounded_u32(entries.len().saturating_add(1))?,
            max: config.bounds.max_queued_change_requests,
        });
    }
    entries.push(ScheduledReviewEntry {
        repository,
        provider_config,
        change_request_id,
    });
    Ok(())
}

fn discover_scheduled_change_request_ids(
    config: &OperatorConfig,
    repository: &ScheduledReviewRepository,
    provider_config: &ForgejoPublicationConfig,
) -> Result<Vec<String>> {
    let base_branch = repository
        .discovery_base_branch
        .as_deref()
        .unwrap_or(provider_config.base_branch.as_str());
    let limit = repository.discovery_limit;
    match repository.provider {
        ProviderKind::Forgejo | ProviderKind::Gitea => {
            let adapter_config = forgejo_adapter_config(provider_config, config.forge_capabilities);
            let transport = UreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = ForgejoForgeClient::new(adapter_config, transport);
            client.list_open_change_request_ids(base_branch, limit, config.bounds)
        }
        ProviderKind::GitHub => {
            let adapter_config = github_adapter_config(provider_config, config.forge_capabilities);
            let transport = GithubUreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = GithubForgeClient::new(adapter_config, transport);
            client.list_open_change_request_ids(base_branch, limit, config.bounds)
        }
    }
}

fn scheduled_provider_config(
    repository: &ScheduledReviewRepository,
) -> Result<&ForgejoPublicationConfig> {
    match repository.provider {
        ProviderKind::Forgejo | ProviderKind::Gitea => {
            repository
                .forgejo
                .as_ref()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "schedule.repositories.forgejo",
                    reason: "scheduled Forgejo/Gitea repository requires explicit configuration"
                        .to_owned(),
                })
        }
        ProviderKind::GitHub => {
            repository
                .github
                .as_ref()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "schedule.repositories.github",
                    reason: "scheduled GitHub repository requires explicit configuration"
                        .to_owned(),
                })
        }
    }
}

fn scheduled_repository_ref(entry: &ScheduledReviewEntry<'_>) -> RepositoryRef {
    RepositoryRef {
        forge: forge_kind_for_provider(entry.repository.provider),
        owner: entry.provider_config.owner.clone(),
        name: entry.provider_config.repository.clone(),
        default_branch: BranchName {
            value: entry.provider_config.base_branch.clone(),
        },
    }
}

fn run_scheduled_review_entry(
    base_config: &OperatorConfig,
    entry: &ScheduledReviewEntry<'_>,
    run_dir: &Path,
    observed_at_unix_ms: u64,
    hermes_mode: Option<ReasoningStageMode>,
    publish_mode: Option<PublishStageMode>,
) -> ReviewScheduleRunReport {
    let mut item_config = base_config.clone();
    item_config.publication = ProviderPublicationPolicy {
        enabled: true,
        provider: Some(entry.repository.provider),
        forgejo: match entry.repository.provider {
            ProviderKind::Forgejo | ProviderKind::Gitea => Some(entry.provider_config.clone()),
            ProviderKind::GitHub => None,
        },
        github: match entry.repository.provider {
            ProviderKind::GitHub => Some(entry.provider_config.clone()),
            ProviderKind::Forgejo | ProviderKind::Gitea => None,
        },
    };
    if let Some(reasoning) = entry.repository.reasoning.as_ref() {
        item_config.reasoning = reasoning.clone();
    }
    let reasoning_cli = scheduled_reasoning_cli_name(base_config, entry)
        .unwrap_or_else(|error| format!("invalid: {error}"));
    let result = run_review_orchestration_from_input(
        &item_config,
        "schedule-provider-fetch",
        run_dir,
        fetch_review_input_from_provider(
            &item_config,
            &entry.change_request_id,
            observed_at_unix_ms,
        ),
        hermes_mode,
        publish_mode,
    );
    match result {
        Ok(report) => ReviewScheduleRunReport {
            provider: entry.repository.provider,
            repository: scheduled_repository_ref(entry),
            change_request_id: entry.change_request_id.clone(),
            reasoning_cli,
            state_dir: run_dir.display().to_string(),
            status: "ok".to_owned(),
            failure_code: None,
            review_report_path: Some(report.review_report_path),
            review_dashboard_path: Some(report.review_dashboard_path),
            error: None,
        },
        Err(error) => ReviewScheduleRunReport {
            provider: entry.repository.provider,
            repository: scheduled_repository_ref(entry),
            change_request_id: entry.change_request_id.clone(),
            reasoning_cli,
            state_dir: run_dir.display().to_string(),
            status: "failed".to_owned(),
            failure_code: Some(review_schedule_child_failure_code(&error)),
            review_report_path: None,
            review_dashboard_path: None,
            error: Some(error.to_string()),
        },
    }
}

fn review_dashboard_report(
    review_report_path: &Path,
    inline_anchor_coverage_path: &Path,
    publish_report_path: Option<&str>,
    review_report: &ReviewRunReport,
    coverage_report: &InlineAnchorCoverageReport,
) -> ReviewDashboardReport {
    let publication_report = review_report.publication_report.as_ref();
    ReviewDashboardReport {
        command: "review-dashboard".to_owned(),
        repository: review_report.repository.clone(),
        change_request_id: review_report.change_request_id.clone(),
        review_report_path: review_report_path.display().to_string(),
        inline_anchor_coverage_path: inline_anchor_coverage_path.display().to_string(),
        publish_report_path: publish_report_path.map(str::to_owned),
        finding_count: review_report.finding_count,
        effect_count: review_report.effect_count,
        escalation_note_count: review_report.escalation_note_count,
        escalation_reason_code_counts: review_report.escalation_reason_code_counts.clone(),
        total_anchor_count: coverage_report.total_anchor_count,
        left_anchor_count: coverage_report.left_anchor_count,
        right_anchor_count: coverage_report.right_anchor_count,
        files_with_anchors: coverage_report.files_with_anchors,
        posted_comment_count: publication_report
            .map(|report| report.posted_comment_count)
            .unwrap_or(0),
        routing_reason_code_counts: publication_report
            .map(|report| report.routing_reason_code_counts.clone())
            .unwrap_or_default(),
    }
}

fn review_schedule_rollup_report(
    mode: &str,
    state_dir: &Path,
    schedule_report_path: &Path,
    skipped_count: u32,
    runs: &[ReviewScheduleRunReport],
) -> Result<ReviewScheduleRollupReport> {
    let mut rollup = ReviewScheduleRollupReport {
        command: "review-schedule-rollup".to_owned(),
        mode: mode.to_owned(),
        state_dir: state_dir.display().to_string(),
        schedule_report_path: schedule_report_path.display().to_string(),
        run_count: bounded_u32(runs.len())?,
        planned_count: 0,
        ok_count: 0,
        failed_count: 0,
        skipped_count,
        failure_code_counts: Vec::new(),
        dashboard_count: 0,
        finding_count: 0,
        effect_count: 0,
        escalation_note_count: 0,
        escalation_reason_code_counts: Vec::new(),
        total_anchor_count: 0,
        left_anchor_count: 0,
        right_anchor_count: 0,
        files_with_anchors: 0,
        posted_comment_count: 0,
        routing_reason_code_counts: Vec::new(),
    };
    for run in runs {
        add_review_schedule_status(&mut rollup, &run.status)?;
        if let Some(path) = run.review_dashboard_path.as_ref() {
            let dashboard_path = PathBuf::from(path);
            let dashboard: ReviewDashboardReport = read_json_file(&dashboard_path)?;
            add_review_dashboard_to_rollup(&mut rollup, &dashboard)?;
        }
    }
    rollup.failure_code_counts = review_schedule_failure_code_counts(runs)?;
    Ok(rollup)
}

fn review_schedule_index_report(
    state_dir: &Path,
    index_report_path: &Path,
    schedule_report_path: &Path,
    rollup_report_path: &Path,
    retention_run_count: u32,
) -> Result<ReviewScheduleIndexReport> {
    let current_entry = ReviewScheduleIndexEntry {
        schedule_report_path: schedule_report_path.display().to_string(),
        rollup_report_path: rollup_report_path.display().to_string(),
    };
    let mut retained_rollups = if index_report_path.exists() {
        let existing_path = index_report_path.to_path_buf();
        let existing_index: ReviewScheduleIndexReport = read_json_file(&existing_path)?;
        existing_index.retained_rollups
    } else {
        Vec::new()
    };
    retained_rollups.push(current_entry.clone());
    retained_rollups.dedup_by(|left, right| {
        left.schedule_report_path == right.schedule_report_path
            && left.rollup_report_path == right.rollup_report_path
    });
    let max_retained_count = if retention_run_count == 0 {
        1
    } else {
        retention_run_count
    };
    let max_retained_count = usize::try_from(max_retained_count).map_err(|error| {
        changebot_core::Error::InvalidPolicy {
            field: "review_schedule.index_retention",
            reason: error.to_string(),
        }
    })?;
    if retained_rollups.len() > max_retained_count {
        let remove_count = retained_rollups.len() - max_retained_count;
        retained_rollups.drain(0..remove_count);
    }
    Ok(ReviewScheduleIndexReport {
        command: "review-schedule-index".to_owned(),
        state_dir: state_dir.display().to_string(),
        latest_schedule_report_path: current_entry.schedule_report_path,
        latest_rollup_report_path: current_entry.rollup_report_path,
        retained_rollups,
    })
}

fn add_review_schedule_status(rollup: &mut ReviewScheduleRollupReport, status: &str) -> Result<()> {
    match status {
        "planned" => rollup.planned_count = checked_add_u32(rollup.planned_count, 1)?,
        "ok" => rollup.ok_count = checked_add_u32(rollup.ok_count, 1)?,
        "failed" => rollup.failed_count = checked_add_u32(rollup.failed_count, 1)?,
        _ => {}
    }
    Ok(())
}

fn review_schedule_failure_code_for_run(
    run: &ReviewScheduleRunReport,
) -> Option<ReviewScheduleFailureCode> {
    if let Some(failure_code) = run.failure_code {
        return Some(failure_code);
    }
    if run.status == "failed" {
        return Some(
            run.error
                .as_deref()
                .map(review_schedule_failure_code_from_text)
                .unwrap_or(ReviewScheduleFailureCode::Other),
        );
    }
    None
}

fn review_schedule_failure_code_counts(
    runs: &[ReviewScheduleRunReport],
) -> Result<Vec<ReviewScheduleFailureCodeCount>> {
    let mut totals = Vec::new();
    for failure_code in [
        ReviewScheduleFailureCode::ConfigError,
        ReviewScheduleFailureCode::LockContention,
        ReviewScheduleFailureCode::ProviderFailure,
        ReviewScheduleFailureCode::ChildReviewFailure,
        ReviewScheduleFailureCode::Other,
    ] {
        let mut count = 0;
        for run in runs {
            if review_schedule_failure_code_for_run(run) == Some(failure_code) {
                count = checked_add_u32(count, 1)?;
            }
        }
        if count > 0 {
            totals.push(ReviewScheduleFailureCodeCount {
                failure_code,
                count,
            });
        }
    }
    Ok(totals)
}

fn review_schedule_child_failure_code(error: &changebot_core::Error) -> ReviewScheduleFailureCode {
    match error {
        changebot_core::Error::InvalidPolicy { field, reason } => {
            review_schedule_invalid_policy_failure_code(field, reason, true)
        }
        changebot_core::Error::CapabilityMismatch { .. } => ReviewScheduleFailureCode::ConfigError,
        changebot_core::Error::InvalidBound { .. }
        | changebot_core::Error::BoundExceeded { .. } => {
            ReviewScheduleFailureCode::ChildReviewFailure
        }
    }
}

fn review_schedule_failure_code_from_text(error: &str) -> ReviewScheduleFailureCode {
    let lower = error.to_ascii_lowercase();
    if lower.contains("another scheduled review run is already active") {
        return ReviewScheduleFailureCode::LockContention;
    }
    if lower.contains("github")
        || lower.contains("forgejo")
        || lower.contains("gitea")
        || lower.contains("provider")
        || lower.contains("token")
        || lower.contains("http")
    {
        return ReviewScheduleFailureCode::ProviderFailure;
    }
    if lower.contains("config") || lower.contains("schedule.") || lower.contains("operator") {
        return ReviewScheduleFailureCode::ConfigError;
    }
    ReviewScheduleFailureCode::Other
}

fn review_schedule_invalid_policy_failure_code(
    field: &str,
    reason: &str,
    is_child_run: bool,
) -> ReviewScheduleFailureCode {
    if field == "review_schedule.lock" {
        return ReviewScheduleFailureCode::LockContention;
    }
    if field.contains("github")
        || field.contains("forgejo")
        || field.contains("gitea")
        || field.contains("provider")
        || field.contains("token")
        || reason.contains("HTTP")
    {
        return ReviewScheduleFailureCode::ProviderFailure;
    }
    if field.contains("config") || field.starts_with("schedule.") || field.contains("reasoning") {
        return ReviewScheduleFailureCode::ConfigError;
    }
    if is_child_run {
        return ReviewScheduleFailureCode::ChildReviewFailure;
    }
    ReviewScheduleFailureCode::Other
}

fn add_review_dashboard_to_rollup(
    rollup: &mut ReviewScheduleRollupReport,
    dashboard: &ReviewDashboardReport,
) -> Result<()> {
    rollup.dashboard_count = checked_add_u32(rollup.dashboard_count, 1)?;
    rollup.finding_count = checked_add_u32(rollup.finding_count, dashboard.finding_count)?;
    rollup.effect_count = checked_add_u32(rollup.effect_count, dashboard.effect_count)?;
    rollup.escalation_note_count = checked_add_u32(
        rollup.escalation_note_count,
        dashboard.escalation_note_count,
    )?;
    rollup.total_anchor_count =
        checked_add_u32(rollup.total_anchor_count, dashboard.total_anchor_count)?;
    rollup.left_anchor_count =
        checked_add_u32(rollup.left_anchor_count, dashboard.left_anchor_count)?;
    rollup.right_anchor_count =
        checked_add_u32(rollup.right_anchor_count, dashboard.right_anchor_count)?;
    rollup.files_with_anchors =
        checked_add_u32(rollup.files_with_anchors, dashboard.files_with_anchors)?;
    rollup.posted_comment_count =
        checked_add_u32(rollup.posted_comment_count, dashboard.posted_comment_count)?;
    add_escalation_reason_code_counts(
        &mut rollup.escalation_reason_code_counts,
        &dashboard.escalation_reason_code_counts,
    )?;
    add_routing_reason_code_counts(
        &mut rollup.routing_reason_code_counts,
        &dashboard.routing_reason_code_counts,
    )?;
    Ok(())
}

fn add_escalation_reason_code_counts(
    totals: &mut Vec<ReviewEscalationReasonCodeCount>,
    incoming: &[ReviewEscalationReasonCodeCount],
) -> Result<()> {
    for count in incoming {
        add_escalation_reason_code_count(totals, count.reason_code, count.count)?;
    }
    Ok(())
}

fn add_escalation_reason_code_count(
    totals: &mut Vec<ReviewEscalationReasonCodeCount>,
    reason_code: ReviewEscalationReasonCode,
    count: u32,
) -> Result<()> {
    if let Some(total) = totals
        .iter_mut()
        .find(|total| total.reason_code == reason_code)
    {
        total.count = checked_add_u32(total.count, count)?;
    } else if count > 0 {
        totals.push(ReviewEscalationReasonCodeCount { reason_code, count });
    }
    Ok(())
}

fn add_routing_reason_code_counts(
    totals: &mut Vec<ReviewCommentRoutingReasonCodeCount>,
    incoming: &[ReviewCommentRoutingReasonCodeCount],
) -> Result<()> {
    for count in incoming {
        add_routing_reason_code_count(totals, count.routing_reason_code, count.count)?;
    }
    Ok(())
}

fn add_routing_reason_code_count(
    totals: &mut Vec<ReviewCommentRoutingReasonCodeCount>,
    routing_reason_code: ReviewCommentRoutingReasonCode,
    count: u32,
) -> Result<()> {
    if let Some(total) = totals
        .iter_mut()
        .find(|total| total.routing_reason_code == routing_reason_code)
    {
        total.count = checked_add_u32(total.count, count)?;
    } else if count > 0 {
        totals.push(ReviewCommentRoutingReasonCodeCount {
            routing_reason_code,
            count,
        });
    }
    Ok(())
}

fn scheduled_reasoning_cli_name(
    base_config: &OperatorConfig,
    entry: &ScheduledReviewEntry<'_>,
) -> Result<String> {
    let policy = entry
        .repository
        .reasoning
        .as_ref()
        .unwrap_or(&base_config.reasoning);
    let config = reasoning_cli_config_from_policy(base_config.bounds, policy)?;
    Ok(config.command_template.name.to_owned())
}

fn run_review_orchestration_from_input(
    config: &OperatorConfig,
    input_source: &str,
    state_dir: &Path,
    input: Result<CodeReviewInput>,
    hermes_mode: Option<ReasoningStageMode>,
    publish_mode: Option<PublishStageMode>,
) -> Result<ReviewOrchestrationReport> {
    let input = input?;
    if input.bounds != config.bounds {
        return invalid_policy(
            "review_orchestrate.config.bounds",
            "review input bounds must match operator config bounds",
        );
    }
    fs::create_dir_all(state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "review_orchestrate.state_dir",
        reason: error.to_string(),
    })?;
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
        let hermes_config = reasoning_cli_config_from_policy(config.bounds, &config.reasoning)?;
        let client = ReasoningCliClient::new(hermes_config);
        let report = run_reasoning_stage(&client, &hermes_requests, mode)?;
        let path = state_dir.join("review-hermes-report.json");
        write_json_file(&path, &report)?;
        stages.push(orchestration_stage("review-hermes", &path));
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
                publish_review_effects_execute(&plan.repository, Some(config), &plan.effects)?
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

    let orchestration_report = ReviewOrchestrationReport {
        command: "review-orchestrate".to_owned(),
        input_source: input_source.to_owned(),
        state_dir: state_dir.display().to_string(),
        review_input_path: review_input_path.display().to_string(),
        inline_anchor_coverage_path: inline_anchor_coverage_path.display().to_string(),
        review_report_path: review_report_path.display().to_string(),
        review_dashboard_path: review_dashboard_path.display().to_string(),
        hermes_requests_path: hermes_requests_path.display().to_string(),
        hermes_report_path: hermes_report.map(|(path, _report)| path),
        publish_report_path: publication_report.map(|(path, _report)| path),
        stage_count: bounded_u32(stages.len())?,
        stages,
    };
    let orchestration_report_path = state_dir.join("review-orchestration-report.json");
    write_json_file(&orchestration_report_path, &orchestration_report)?;
    Ok(orchestration_report)
}

fn scheduled_run_dir_name(index: usize, entry: &ScheduledReviewEntry<'_>) -> Result<String> {
    Ok(format!(
        "{:04}-{}-{}-{}",
        index,
        safe_path_component(&entry.provider_config.owner)?,
        safe_path_component(&entry.provider_config.repository)?,
        safe_path_component(&entry.change_request_id)?
    ))
}

fn safe_path_component(value: &str) -> Result<String> {
    validate_non_empty_cli("review_schedule.path_component", value)?;
    let mut output = String::new();
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            output.push(ch);
        } else {
            output.push('-');
        }
    }
    if output.len() > 64 {
        output.truncate(64);
    }
    Ok(output)
}

fn apply_review_schedule_retention(runs_dir: &Path, keep: u32) -> Result<Vec<String>> {
    if keep == 0 {
        return Ok(Vec::new());
    }
    let mut dirs = Vec::new();
    for entry in fs::read_dir(runs_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "review_schedule.retention",
        reason: error.to_string(),
    })? {
        let entry = entry.map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "review_schedule.retention",
            reason: error.to_string(),
        })?;
        let file_type =
            entry
                .file_type()
                .map_err(|error| changebot_core::Error::InvalidPolicy {
                    field: "review_schedule.retention",
                    reason: error.to_string(),
                })?;
        if file_type.is_dir() {
            dirs.push(entry.path());
        }
    }
    dirs.sort();
    let keep = keep as usize;
    if dirs.len() <= keep {
        return Ok(Vec::new());
    }
    let remove_count = dirs.len() - keep;
    let mut removed = Vec::new();
    for path in dirs.into_iter().take(remove_count) {
        fs::remove_dir_all(&path).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "review_schedule.retention",
            reason: error.to_string(),
        })?;
        removed.push(path.display().to_string());
    }
    Ok(removed)
}

fn fetch_review_input_from_provider(
    config: &OperatorConfig,
    change_request_id: &str,
    observed_at_unix_ms: u64,
) -> Result<CodeReviewInput> {
    validate_non_empty_cli("review_fetch.change_request", change_request_id)?;
    let provider = require_enabled_publication(&config.publication)?;
    let provider_config = require_provider_config(&config.publication, provider)?;
    let forge = forge_kind_for_provider(provider);
    match provider {
        ProviderKind::Forgejo | ProviderKind::Gitea => {
            let adapter_config = forgejo_adapter_config(provider_config, config.forge_capabilities);
            let transport = UreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = ForgejoForgeClient::new(adapter_config, transport);
            client.fetch_code_review_input(
                forge,
                change_request_id,
                config.bounds,
                review_policy_from_config(config),
                observed_at_unix_ms,
            )
        }
        ProviderKind::GitHub => {
            let adapter_config = github_adapter_config(provider_config, config.forge_capabilities);
            let transport = GithubUreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = GithubForgeClient::new(adapter_config, transport);
            client.fetch_code_review_input(
                forge,
                change_request_id,
                config.bounds,
                review_policy_from_config(config),
                observed_at_unix_ms,
            )
        }
    }
}

fn parse_review_publish_stage_mode(
    options: &ParsedOptions<'_>,
) -> Result<Option<PublishStageMode>> {
    let dry_run = options.has_flag("--publish-dry-run");
    let execute = options.has_flag("--publish-execute");
    if dry_run && execute {
        return invalid_policy(
            "review_publish_stage_mode",
            "review-orchestrate requires at most one of --publish-dry-run or --publish-execute",
        );
    }
    Ok(match (dry_run, execute) {
        (true, false) => Some(PublishStageMode::DryRun),
        (false, true) => Some(PublishStageMode::Execute),
        _ => None,
    })
}

fn run_review(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let input_path = require_path(&options, "--input")?;
    let input: CodeReviewInput = read_json_file(&input_path)?;
    let bounds = input.bounds;
    let forge_capabilities = input.forge_capabilities;
    let operator_config = read_optional_operator_config(&options)?;
    if let Some(config) = operator_config.as_ref()
        && config.bounds != bounds
    {
        return invalid_policy(
            "review.config.bounds",
            "review input bounds must match operator config bounds when config is supplied",
        );
    }
    let mode = parse_review_mode(&options)?;
    let plan = plan_code_review_run(input)?;
    let hermes_requests = extract_reasoning_requests("review", &plan.effects)?;
    let hermes_report = match mode {
        ReviewMode::HermesDryRun => {
            let config = reasoning_cli_config_from_options(
                &options,
                bounds,
                operator_config.as_ref().map(|config| &config.reasoning),
            )?;
            let client = ReasoningCliClient::new(config);
            Some(run_reasoning_stage(
                &client,
                &hermes_requests,
                ReasoningStageMode::DryRun,
            )?)
        }
        ReviewMode::HermesExecute => {
            let config = reasoning_cli_config_from_options(
                &options,
                bounds,
                operator_config.as_ref().map(|config| &config.reasoning),
            )?;
            let client = ReasoningCliClient::new(config);
            Some(run_reasoning_stage(
                &client,
                &hermes_requests,
                ReasoningStageMode::Execute,
            )?)
        }
        ReviewMode::DryRun | ReviewMode::PublishDryRun | ReviewMode::PublishExecute => None,
    };
    let publication_report = match mode {
        ReviewMode::PublishDryRun => Some(publish_review_effects_dry_run(
            &plan.repository,
            forge_capabilities,
            &plan.effects,
        )?),
        ReviewMode::PublishExecute => Some(publish_review_effects_execute(
            &plan.repository,
            operator_config.as_ref(),
            &plan.effects,
        )?),
        ReviewMode::DryRun | ReviewMode::HermesDryRun | ReviewMode::HermesExecute => None,
    };
    let escalation_notes = review_escalation_notes(&plan.effects)?;
    let escalation_reason_code_counts = review_escalation_reason_code_counts(&escalation_notes);
    let report = ReviewRunReport {
        command: "review".to_owned(),
        mode: review_mode_name(mode).to_owned(),
        repository: plan.repository.clone(),
        change_request_id: plan.change_request.id.clone(),
        finding_count: bounded_u32(plan.findings.len())?,
        effect_count: bounded_u32(plan.effects.len())?,
        escalation_note_count: bounded_u32(escalation_notes.len())?,
        escalation_reason_code_counts,
        escalation_notes,
        plan,
        hermes_requests,
        hermes_report,
        publication_report,
    };
    to_json(&report)
}

fn parse_review_mode(options: &ParsedOptions<'_>) -> Result<ReviewMode> {
    let modes = [
        ("--dry-run", ReviewMode::DryRun),
        ("--hermes-dry-run", ReviewMode::HermesDryRun),
        ("--hermes-execute", ReviewMode::HermesExecute),
        ("--publish-dry-run", ReviewMode::PublishDryRun),
        ("--publish-execute", ReviewMode::PublishExecute),
    ];
    let mut selected = None;
    for (flag, mode) in modes {
        if options.has_flag(flag) {
            if selected.is_some() {
                return invalid_policy(
                    "review.mode",
                    "review requires exactly one of --dry-run, --hermes-dry-run, --hermes-execute, --publish-dry-run, or --publish-execute",
                );
            }
            selected = Some(mode);
        }
    }
    match selected {
        Some(mode) => Ok(mode),
        None => invalid_policy(
            "review.mode",
            "review requires exactly one of --dry-run, --hermes-dry-run, --hermes-execute, --publish-dry-run, or --publish-execute",
        ),
    }
}

fn review_mode_name(mode: ReviewMode) -> &'static str {
    match mode {
        ReviewMode::DryRun => "dry-run",
        ReviewMode::HermesDryRun => "hermes-dry-run",
        ReviewMode::HermesExecute => "hermes-execute",
        ReviewMode::PublishDryRun => "publish-dry-run",
        ReviewMode::PublishExecute => "publish-execute",
    }
}

fn publish_review_effects_dry_run(
    repository: &RepositoryRef,
    capabilities: ForgeCapabilities,
    effects: &[Effect],
) -> Result<ReviewPublicationReport> {
    let client = InMemoryForgeClient::new(capabilities);
    publish_review_effects_with_client(repository, &client, effects, "dry-run", true)
}

fn publish_review_effects_execute(
    review_repository: &RepositoryRef,
    config: Option<&OperatorConfig>,
    effects: &[Effect],
) -> Result<ReviewPublicationReport> {
    let config = config.ok_or(changebot_core::Error::InvalidPolicy {
        field: "review.config",
        reason: "review --publish-execute requires --config with enabled provider publication"
            .to_owned(),
    })?;
    let provider = require_enabled_publication(&config.publication)?;
    let provider_config = require_provider_config(&config.publication, provider)?;
    let provider_repository = repository_from_publication(provider, provider_config);
    validate_review_repository_matches_publication(review_repository, &provider_repository)?;
    validate_review_effects_supported_for_provider(effects)?;
    match provider {
        ProviderKind::Forgejo | ProviderKind::Gitea => {
            let adapter_config = forgejo_adapter_config(provider_config, config.forge_capabilities);
            let transport = UreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = ForgejoForgeClient::new(adapter_config, transport);
            publish_review_effects_with_client(
                review_repository,
                &client,
                effects,
                "execute",
                false,
            )
        }
        ProviderKind::GitHub => {
            let adapter_config = github_adapter_config(provider_config, config.forge_capabilities);
            let transport = GithubUreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = GithubForgeClient::new(adapter_config, transport);
            publish_review_effects_with_client(
                review_repository,
                &client,
                effects,
                "execute",
                false,
            )
        }
    }
}

fn review_comment_routing_reason_code(
    comment: &ReviewCommentDraft,
    channel: ReviewCommentPublicationChannel,
) -> ReviewCommentRoutingReasonCode {
    if channel == ReviewCommentPublicationChannel::Inline {
        return ReviewCommentRoutingReasonCode::InlinePosted;
    }

    let Some(anchor) = &comment.inline_anchor else {
        return ReviewCommentRoutingReasonCode::MissingInlineAnchor;
    };

    if anchor.start_line.is_some() || anchor.start_side.is_some() {
        return ReviewCommentRoutingReasonCode::RangeUnsupported;
    }

    ReviewCommentRoutingReasonCode::ProviderInlineUnavailable
}

fn review_comment_routing_reason_code_counts(
    details: &[ReviewPublishedCommentDetail],
) -> Vec<ReviewCommentRoutingReasonCodeCount> {
    let mut inline_posted_count = 0_u32;
    let mut missing_inline_anchor_count = 0_u32;
    let mut range_unsupported_count = 0_u32;
    let mut provider_inline_unavailable_count = 0_u32;

    for detail in details {
        match detail.routing_reason_code {
            ReviewCommentRoutingReasonCode::InlinePosted => {
                inline_posted_count = inline_posted_count.saturating_add(1);
            }
            ReviewCommentRoutingReasonCode::MissingInlineAnchor => {
                missing_inline_anchor_count = missing_inline_anchor_count.saturating_add(1);
            }
            ReviewCommentRoutingReasonCode::RangeUnsupported => {
                range_unsupported_count = range_unsupported_count.saturating_add(1);
            }
            ReviewCommentRoutingReasonCode::ProviderInlineUnavailable => {
                provider_inline_unavailable_count =
                    provider_inline_unavailable_count.saturating_add(1);
            }
        }
    }

    let mut counts = Vec::with_capacity(4);
    if inline_posted_count > 0 {
        counts.push(ReviewCommentRoutingReasonCodeCount {
            routing_reason_code: ReviewCommentRoutingReasonCode::InlinePosted,
            count: inline_posted_count,
        });
    }
    if missing_inline_anchor_count > 0 {
        counts.push(ReviewCommentRoutingReasonCodeCount {
            routing_reason_code: ReviewCommentRoutingReasonCode::MissingInlineAnchor,
            count: missing_inline_anchor_count,
        });
    }
    if range_unsupported_count > 0 {
        counts.push(ReviewCommentRoutingReasonCodeCount {
            routing_reason_code: ReviewCommentRoutingReasonCode::RangeUnsupported,
            count: range_unsupported_count,
        });
    }
    if provider_inline_unavailable_count > 0 {
        counts.push(ReviewCommentRoutingReasonCodeCount {
            routing_reason_code: ReviewCommentRoutingReasonCode::ProviderInlineUnavailable,
            count: provider_inline_unavailable_count,
        });
    }
    counts
}

fn publish_review_effects_with_client(
    repository: &RepositoryRef,
    client: &impl ForgeClient,
    effects: &[Effect],
    mode: &str,
    allow_patch_artifacts: bool,
) -> Result<ReviewPublicationReport> {
    let mut skipped_effect_count = 0u32;
    let mut comment_urls = Vec::new();
    let mut comment_details = Vec::new();
    let mut review_urls = Vec::new();
    let mut patch_artifacts = Vec::new();
    for effect in effects {
        match effect {
            Effect::PostReviewComment { comment } => {
                let result = client.post_review_comment(repository, comment)?;
                let routing_reason_code =
                    review_comment_routing_reason_code(comment, result.channel);
                comment_urls.push(result.url.clone());
                comment_details.push(ReviewPublishedCommentDetail {
                    id: result.id,
                    url: result.url,
                    channel: result.channel,
                    routing_reason_code,
                });
            }
            Effect::SubmitReview { summary } => {
                let result = client.submit_review(repository, summary)?;
                review_urls.push(result.url);
            }
            Effect::ProduceReviewPatch { patch } => {
                if !allow_patch_artifacts {
                    return invalid_policy(
                        "review.publish_execute.patch",
                        "provider-backed review patch publication is not implemented",
                    );
                }
                let result = client.publish_review_patch(repository, patch)?;
                patch_artifacts.push(result.artifact_path);
            }
            _ => {
                skipped_effect_count = skipped_effect_count.saturating_add(1);
            }
        }
    }
    let routing_reason_code_counts = review_comment_routing_reason_code_counts(&comment_details);
    Ok(ReviewPublicationReport {
        mode: mode.to_owned(),
        posted_comment_count: bounded_u32(comment_urls.len())?,
        submitted_review_count: bounded_u32(review_urls.len())?,
        patch_artifact_count: bounded_u32(patch_artifacts.len())?,
        skipped_effect_count,
        comment_urls,
        routing_reason_code_counts,
        comment_details,
        review_urls,
        patch_artifacts,
    })
}

fn validate_review_repository_matches_publication(
    review_repository: &RepositoryRef,
    provider_repository: &RepositoryRef,
) -> Result<()> {
    if review_repository.forge != provider_repository.forge
        || review_repository.owner != provider_repository.owner
        || review_repository.name != provider_repository.name
        || review_repository.default_branch.value != provider_repository.default_branch.value
    {
        return invalid_policy(
            "review.repository",
            "review input repository must match configured provider publication repository",
        );
    }
    Ok(())
}

fn validate_review_effects_supported_for_provider(effects: &[Effect]) -> Result<()> {
    for effect in effects {
        if matches!(effect, Effect::ProduceReviewPatch { .. }) {
            return invalid_policy(
                "review.publish_execute.patch",
                "provider-backed review patch publication is not implemented",
            );
        }
    }
    Ok(())
}

fn run_hermes(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let is_dry_run = options.has_flag("--dry-run");
    let should_execute = options.has_flag("--execute");
    validate_hermes_mode(is_dry_run, should_execute)?;
    let request_path = require_path(&options, "--request")?;
    let request: HermesRequest = read_json_file(&request_path)?;
    let operator_config = if let Some(config_path) = options.path_value("--config")? {
        let config: OperatorConfig = read_json_file(&config_path)?;
        validate_operator_config(&config)?;
        Some(config)
    } else {
        None
    };
    let bounds = operator_config
        .as_ref()
        .map_or_else(RunBounds::conservative_default, |config| config.bounds);
    let config = reasoning_cli_config_from_options(
        &options,
        bounds,
        operator_config.as_ref().map(|config| &config.reasoning),
    )?;
    let client = ReasoningCliClient::new(config);
    client.validate_request(&request)?;
    let report = run_reasoning_request(
        &client,
        client.command_template_name(),
        &request,
        if is_dry_run {
            ReasoningStageMode::DryRun
        } else {
            ReasoningStageMode::Execute
        },
    )?;
    to_json(&report)
}

fn run_reasoning_request(
    client: &impl ReasoningClient,
    command: &str,
    request: &HermesRequest,
    mode: ReasoningStageMode,
) -> Result<ReasoningAskReport> {
    match mode {
        ReasoningStageMode::DryRun => Ok(ReasoningAskReport {
            command: command.to_owned(),
            mode: "dry-run".to_owned(),
            purpose: request.purpose,
            status: format!("request validated; {command} was not invoked"),
            raw_response: None,
            validated_summary: None,
            typed_response: None,
        }),
        ReasoningStageMode::Execute => {
            let response = client.ask(request)?;
            Ok(ReasoningAskReport {
                command: command.to_owned(),
                mode: "execute".to_owned(),
                purpose: request.purpose,
                status: "validated".to_owned(),
                raw_response: Some(response.raw_response),
                validated_summary: Some(response.validated_summary),
                typed_response: Some(response.typed_response),
            })
        }
    }
}

fn validate_hermes_mode(is_dry_run: bool, should_execute: bool) -> Result<()> {
    if is_dry_run == should_execute {
        return invalid_policy(
            "hermes_mode",
            "hermes requires exactly one of --dry-run or --execute",
        );
    }
    Ok(())
}

fn reasoning_cli_config_from_options(
    options: &ParsedOptions<'_>,
    bounds: RunBounds,
    reasoning_policy: Option<&ReasoningOperatorPolicy>,
) -> Result<ReasoningCliConfig> {
    let mut config = if let Some(policy) = reasoning_policy {
        reasoning_cli_config_from_policy(bounds, policy)?
    } else {
        ReasoningCliConfig::default_for_bounds(bounds)
    };
    if let Some(binary) = options.string_value("--binary") {
        config.binary = binary.to_owned();
    }
    if let Some(cli) = options.string_value("--cli") {
        config.command_template = ReasoningCliProfile::parse(cli)?.command_template();
    }
    if let Some(model) = options.string_value("--model") {
        config.model = Some(model.to_owned());
    }
    if let Some(provider) = options.string_value("--provider") {
        config.provider = Some(provider.to_owned());
    }
    if let Some(toolsets) = options.string_value("--toolsets") {
        config.toolsets = Some(toolsets.to_owned());
    }
    if let Some(timeout_secs) = options.u32_value("--timeout-secs")? {
        config.timeout_secs = u64::from(timeout_secs);
    }
    if let Some(max_stdout_bytes) = options.u32_value("--max-stdout-bytes")? {
        config.max_stdout_bytes = max_stdout_bytes;
    }
    if let Some(max_stderr_bytes) = options.u32_value("--max-stderr-bytes")? {
        config.max_stderr_bytes = max_stderr_bytes;
    }
    config.validate()?;
    Ok(config)
}

fn run_orchestrate(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let is_dry_run = options.has_flag("--dry-run");
    let should_execute = options.has_flag("--execute");
    validate_apply_mode(is_dry_run, should_execute, &options)?;
    let publish_mode = parse_publish_stage_mode(&options, should_execute)?;
    let hermes_mode = parse_reasoning_stage_mode(&options)?;
    let plan_input_path = require_path(&options, "--plan-input")?;
    let config_path = require_path(&options, "--config")?;
    let state_dir = require_path(&options, "--state-dir")?;
    let root = require_path(&options, "--root")?;
    let config: OperatorConfig = read_json_file(&config_path)?;
    validate_operator_config(&config)?;
    fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "--state-dir",
        reason: error.to_string(),
    })?;

    let mut stages = Vec::with_capacity(4);
    let scan_report_path = if let Some(scan_root) = options.path_value("--scan-root")? {
        let limits = CargoDiscoveryLimits {
            max_depth: options.u32_value("--max-depth")?.unwrap_or(12),
            max_manifests: options.u32_value("--max-manifests")?.unwrap_or(256),
        };
        let discovery = CargoManifestDiscovery::new(scan_root.clone(), limits)?;
        let manifests = discovery.discover()?;
        let report = ScanReport {
            command: "scan".to_owned(),
            root: scan_root.display().to_string(),
            manifest_count: bounded_u32(manifests.len())?,
            manifests,
        };
        let path = state_dir.join("scan-report.json");
        write_json_file(&path, &report)?;
        stages.push(orchestration_stage("scan", &path));
        Some(path.display().to_string())
    } else {
        None
    };

    let plan = plan_from_input_file(&plan_input_path, Some(&config))?;
    let hermes_requests = extract_reasoning_requests("orchestrate", &plan.effects)?;
    let plan_path = state_dir.join("plan.json");
    write_json_file(&plan_path, &plan)?;
    stages.push(orchestration_stage("plan", &plan_path));

    let hermes_requests_path = if hermes_requests.requests.is_empty() {
        None
    } else {
        let path = state_dir.join("hermes-requests.json");
        write_json_file(&path, &hermes_requests)?;
        stages.push(orchestration_stage("hermes-requests", &path));
        Some(path.display().to_string())
    };

    let hermes_report_path = if let Some(mode) = hermes_mode {
        let config =
            reasoning_cli_config_from_options(&options, config.bounds, Some(&config.reasoning))?;
        let client = ReasoningCliClient::new(config);
        let report = run_reasoning_stage(&client, &hermes_requests, mode)?;
        let path = state_dir.join("hermes-report.json");
        write_json_file(&path, &report)?;
        stages.push(orchestration_stage("hermes", &path));
        Some(path.display().to_string())
    } else {
        None
    };

    let execution_plan = build_apply_execution_plan(&root, &plan.effects, &options)?;
    let execution_report = if should_execute {
        Some(execute_command_execution_plan(
            &execution_plan,
            CommandRunnerLimits::conservative_default(),
        )?)
    } else {
        None
    };
    let apply_report = ApplyReport {
        command: "apply".to_owned(),
        mode: if should_execute { "execute" } else { "dry-run" }.to_owned(),
        effect_count: bounded_u32(plan.effects.len())?,
        effects: plan.effects,
        execution_plan,
        execution_report,
    };
    let apply_report_path = state_dir.join("apply-report.json");
    write_json_file(&apply_report_path, &apply_report)?;
    stages.push(orchestration_stage("apply", &apply_report_path));

    let publish_report_path = if let Some(mode) = publish_mode {
        let publish_report = publish_from_apply_report(
            &apply_report,
            &config,
            matches!(mode, PublishStageMode::DryRun),
        )?;
        let path = state_dir.join("publish-report.json");
        write_json_file(&path, &publish_report)?;
        stages.push(orchestration_stage("publish", &path));
        Some(path.display().to_string())
    } else {
        None
    };

    let report = OrchestrationReport {
        command: "orchestrate".to_owned(),
        mode: if should_execute { "execute" } else { "dry-run" }.to_owned(),
        state_dir: state_dir.display().to_string(),
        scan_report_path,
        plan_path: plan_path.display().to_string(),
        hermes_requests_path,
        hermes_report_path,
        apply_report_path: apply_report_path.display().to_string(),
        publish_report_path,
        stage_count: bounded_u32(stages.len())?,
        stages,
    };
    let orchestration_report_path = state_dir.join("orchestration-report.json");
    write_json_file(&orchestration_report_path, &report)?;
    to_json(&report)
}

fn parse_reasoning_stage_mode(options: &ParsedOptions<'_>) -> Result<Option<ReasoningStageMode>> {
    let dry_run = options.has_flag("--hermes-dry-run");
    let execute = options.has_flag("--hermes-execute");
    if dry_run && execute {
        return invalid_policy(
            "hermes_stage_mode",
            "orchestrate requires at most one of --hermes-dry-run or --hermes-execute",
        );
    }
    if dry_run {
        return Ok(Some(ReasoningStageMode::DryRun));
    }
    if execute {
        return Ok(Some(ReasoningStageMode::Execute));
    }
    Ok(None)
}

fn extract_reasoning_requests(
    command: &str,
    effects: &[Effect],
) -> Result<ReasoningRequestsArtifact> {
    let mut requests = Vec::new();
    for (index, effect) in effects.iter().enumerate() {
        if let Effect::AskHermes { request } = effect {
            requests.push(ReasoningRequestArtifact {
                effect_index: bounded_u32(index)?,
                request: request.clone(),
            });
        }
    }
    Ok(ReasoningRequestsArtifact {
        command: command.to_owned(),
        request_count: bounded_u32(requests.len())?,
        requests,
    })
}

fn run_reasoning_stage(
    client: &ReasoningCliClient<StdReasoningCommandRunner>,
    requests: &ReasoningRequestsArtifact,
    mode: ReasoningStageMode,
) -> Result<ReasoningStageReport> {
    let mut reports = Vec::with_capacity(requests.requests.len());
    for artifact in &requests.requests {
        client.validate_request(&artifact.request)?;
        reports.push(run_reasoning_request(
            client,
            client.command_template_name(),
            &artifact.request,
            mode,
        )?);
    }
    Ok(ReasoningStageReport {
        command: "orchestrate".to_owned(),
        mode: match mode {
            ReasoningStageMode::DryRun => "dry-run".to_owned(),
            ReasoningStageMode::Execute => "execute".to_owned(),
        },
        request_count: bounded_u32(reports.len())?,
        reports,
    })
}

fn parse_publish_stage_mode(
    options: &ParsedOptions<'_>,
    should_execute_apply: bool,
) -> Result<Option<PublishStageMode>> {
    let dry_run = options.has_flag("--publish-dry-run");
    let execute = options.has_flag("--publish-execute");
    if dry_run && execute {
        return invalid_policy(
            "publish_stage_mode",
            "orchestrate requires at most one of --publish-dry-run or --publish-execute",
        );
    }
    if (dry_run || execute) && !should_execute_apply {
        return invalid_policy(
            "publish_stage_mode",
            "publish stages require orchestrate --execute so guarded apply evidence exists",
        );
    }
    Ok(match (dry_run, execute) {
        (true, false) => Some(PublishStageMode::DryRun),
        (false, true) => Some(PublishStageMode::Execute),
        _ => None,
    })
}

fn orchestration_stage(name: &str, path: &Path) -> OrchestrationStageReport {
    OrchestrationStageReport {
        name: name.to_owned(),
        status: "ok".to_owned(),
        artifact_path: path.display().to_string(),
    }
}

fn require_enabled_publication(policy: &ProviderPublicationPolicy) -> Result<ProviderKind> {
    if !policy.enabled {
        return invalid_policy(
            "publication.enabled",
            "publication must be enabled explicitly",
        );
    }
    policy.provider.ok_or(changebot_core::Error::InvalidPolicy {
        field: "publication.provider",
        reason: "enabled publication requires a provider".to_owned(),
    })
}

fn require_provider_config(
    policy: &ProviderPublicationPolicy,
    provider: ProviderKind,
) -> Result<&ForgejoPublicationConfig> {
    match provider {
        ProviderKind::Forgejo | ProviderKind::Gitea => {
            policy
                .forgejo
                .as_ref()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "publication.forgejo",
                    reason: "enabled Forgejo/Gitea publication requires explicit configuration"
                        .to_owned(),
                })
        }
        ProviderKind::GitHub => {
            policy
                .github
                .as_ref()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "publication.github",
                    reason: "enabled GitHub publication requires explicit configuration".to_owned(),
                })
        }
    }
}

fn forge_kind_for_provider(provider: ProviderKind) -> ForgeKind {
    match provider {
        ProviderKind::Forgejo => ForgeKind::Forgejo,
        ProviderKind::Gitea => ForgeKind::Gitea,
        ProviderKind::GitHub => ForgeKind::GitHub,
    }
}

fn repository_from_publication(
    provider: ProviderKind,
    config: &ForgejoPublicationConfig,
) -> RepositoryRef {
    RepositoryRef {
        forge: forge_kind_for_provider(provider),
        owner: config.owner.clone(),
        name: config.repository.clone(),
        default_branch: BranchName {
            value: config.base_branch.clone(),
        },
    }
}

fn forgejo_adapter_config(
    config: &ForgejoPublicationConfig,
    capabilities: ForgeCapabilities,
) -> ForgejoAdapterConfig {
    ForgejoAdapterConfig {
        api_base_url: config.api_base_url.clone(),
        owner: config.owner.clone(),
        repository: config.repository.clone(),
        base_branch: config.base_branch.clone(),
        head_branch: config.head_branch.clone(),
        token: ForgejoTokenSource::Env {
            name: config.token_env.clone(),
        },
        capabilities,
        max_response_bytes: config.max_response_bytes,
    }
}

fn github_adapter_config(
    config: &ForgejoPublicationConfig,
    capabilities: ForgeCapabilities,
) -> GithubAdapterConfig {
    GithubAdapterConfig {
        api_base_url: config.api_base_url.clone(),
        owner: config.owner.clone(),
        repository: config.repository.clone(),
        base_branch: config.base_branch.clone(),
        head_branch: config.head_branch.clone(),
        token: GithubTokenSource::Env {
            name: config.token_env.clone(),
        },
        capabilities,
        max_response_bytes: config.max_response_bytes,
    }
}

fn validate_provider_publication_readiness(
    provider: ProviderKind,
    config: &ForgejoPublicationConfig,
    execution_report: &CommandExecutionReport,
) -> Result<()> {
    match provider {
        ProviderKind::Forgejo | ProviderKind::Gitea | ProviderKind::GitHub => {
            validate_remote_head_branch_evidence(config, execution_report)
        }
    }
}

fn validate_remote_head_branch_evidence(
    config: &ForgejoPublicationConfig,
    execution_report: &CommandExecutionReport,
) -> Result<()> {
    let Some(commit) = execution_report.prepared_commit.as_ref() else {
        return invalid_policy(
            "publication.pushed_ref",
            "Forgejo/Gitea publication requires prepared commit evidence",
        );
    };
    let Some(push) = commit.pushed_ref.as_ref() else {
        return invalid_policy(
            "publication.pushed_ref",
            "Forgejo/Gitea publication requires pushed-ref evidence from apply --push-remote",
        );
    };
    let expected_ref = format!("refs/heads/{}", commit.branch_name);
    if push.ref_name != expected_ref {
        return invalid_policy(
            "publication.pushed_ref",
            "prepared commit pushed ref must match refs/heads/<prepared-branch>",
        );
    }
    if push.commit_id != commit.commit_id {
        return invalid_policy(
            "publication.pushed_ref",
            "prepared commit pushed-ref commit id must match prepared commit id",
        );
    }
    if config.head_branch != commit.branch_name {
        return invalid_policy(
            "publication.forgejo.head_branch",
            "configured head branch must match prepared pushed branch",
        );
    }
    for draft in &execution_report.change_request_drafts {
        if draft.branch_name != config.head_branch {
            return invalid_policy(
                "publication.forgejo.head_branch",
                "configured head branch must match every prepared draft branch",
            );
        }
        if draft.pushed_ref.as_deref() != Some(push.ref_name.as_str()) {
            return invalid_policy(
                "publication.pushed_ref",
                "every prepared draft must include pushed-ref evidence matching the prepared commit",
            );
        }
        if draft.commit_id.as_deref() != Some(commit.commit_id.as_str()) {
            return invalid_policy(
                "publication.pushed_ref",
                "every prepared draft commit id must match the pushed commit",
            );
        }
    }
    Ok(())
}

struct DryRunForge {
    capabilities: ForgeCapabilities,
}

impl changebot_std::ForgeClient for DryRunForge {
    fn capabilities(&self, _repository: &RepositoryRef) -> Result<ForgeCapabilities> {
        Ok(self.capabilities)
    }

    fn open_change_request(
        &self,
        _repository: &RepositoryRef,
        draft: &ChangeRequestDraft,
    ) -> Result<ChangeRequestResult> {
        Ok(ChangeRequestResult {
            id: format!("dry-run:{}", draft.branch_name),
            url: format!("dry-run://changebot/change-requests/{}", draft.branch_name),
            is_draft: draft.mode == PublicationMode::DraftChangeRequest,
        })
    }

    fn publish_patch_series(
        &self,
        _repository: &RepositoryRef,
        _branch_name: &str,
        _updates: &[UpdateCandidate],
    ) -> Result<PatchSeriesResult> {
        invalid_policy(
            "publish.dry_run",
            "patch-series publication is not part of dry-run",
        )
    }

    fn post_review_comment(
        &self,
        _repository: &RepositoryRef,
        _comment: &ReviewCommentDraft,
    ) -> Result<ReviewCommentResult> {
        invalid_policy("publish.dry_run", "review comments are not part of dry-run")
    }

    fn submit_review(
        &self,
        _repository: &RepositoryRef,
        _summary: &ReviewSummaryDraft,
    ) -> Result<ReviewSubmissionResult> {
        invalid_policy(
            "publish.dry_run",
            "review submission is not part of dry-run",
        )
    }

    fn publish_review_patch(
        &self,
        _repository: &RepositoryRef,
        _patch: &ReviewPatchDraft,
    ) -> Result<PatchSeriesResult> {
        invalid_policy("publish.dry_run", "review patches are not part of dry-run")
    }
}

fn run_config(args: &[String]) -> Result<String> {
    if args
        .first()
        .is_some_and(|arg| matches!(arg.as_str(), "help" | "--help" | "-h"))
    {
        return Ok(config_help_text());
    }
    if args.first().is_some_and(|arg| arg == "lint") {
        return run_config_lint(rest_args(args)?);
    }
    let options = parse_options(args)?;
    let input_path = require_path(&options, "--input")?;
    let config: OperatorConfig = read_json_file(&input_path)?;
    validate_operator_config(&config)?;
    to_json(&config)
}

fn run_config_lint(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let input_path = require_path(&options, "--input")?;
    let output_path = options.path_value("--output")?;
    let kind = parse_config_lint_kind(require_string(&options, "--kind")?)?;
    match config_lint_report_for_file(kind, &input_path) {
        Ok(report) => {
            if let Some(path) = &output_path {
                write_json_file(path, &report)?;
            }
            to_json(&report)
        }
        Err(boxed) => {
            let (error, report) = *boxed;
            if let Some(path) = &output_path {
                write_json_file(path, &report)?;
            }
            Err(error)
        }
    }
}

fn config_lint_report_for_file(
    kind: ConfigLintKind,
    input_path: &Path,
) -> std::result::Result<ConfigLintReport, Box<(changebot_core::Error, ConfigLintReport)>> {
    match lint_config_file(kind, input_path) {
        Ok(()) => Ok(config_lint_report(kind, input_path, "ok", Vec::new())),
        Err(error) => {
            let diagnostics = vec![config_lint_diagnostic_from_error(&error)];
            let report = config_lint_report(kind, input_path, "error", diagnostics);
            Err(Box::new((error, report)))
        }
    }
}

fn config_lint_report(
    kind: ConfigLintKind,
    input_path: &Path,
    status: &str,
    diagnostics: Vec<ConfigLintDiagnostic>,
) -> ConfigLintReport {
    ConfigLintReport {
        command: "config lint".to_owned(),
        mode: "read-only".to_owned(),
        input_path: input_path.display().to_string(),
        kind: kind.as_str().to_owned(),
        status: status.to_owned(),
        diagnostic_count: bounded_u32(diagnostics.len()).unwrap_or(u32::MAX),
        diagnostics,
    }
}

fn config_lint_diagnostic_from_error(error: &changebot_core::Error) -> ConfigLintDiagnostic {
    let (field, message) = match error {
        changebot_core::Error::InvalidPolicy { field, reason } => (*field, reason.clone()),
        changebot_core::Error::InvalidBound { field } => {
            (*field, "bound value must be greater than zero".to_owned())
        }
        changebot_core::Error::BoundExceeded { field, actual, max } => (
            *field,
            format!("bound exceeded: actual {actual} is greater than max {max}"),
        ),
        changebot_core::Error::CapabilityMismatch { capability } => {
            (*capability, "selected capability is unsupported".to_owned())
        }
    };
    ConfigLintDiagnostic {
        code: config_lint_diagnostic_code(field, &message).to_owned(),
        severity: "error".to_owned(),
        field: field.to_owned(),
        artifact_role: config_lint_artifact_role(field).map(str::to_owned),
        path: extract_backtick_path(&message),
        message,
    }
}

fn config_lint_diagnostic_code(field: &str, message: &str) -> &'static str {
    if message.contains("artifact kind mismatch") {
        "artifact_kind_mismatch"
    } else if message.contains("path unavailable") {
        "artifact_path_unavailable"
    } else if message.contains("expected file") {
        "artifact_path_not_file"
    } else if message.contains("stale Tiger Style policy field") {
        "stale_policy_field"
    } else if message.contains("unsupported") {
        "unsupported_value"
    } else if message.contains("bound exceeded") || field.contains("max_") {
        "bounds_violation"
    } else {
        "validation_error"
    }
}

fn config_lint_artifact_role(field: &str) -> Option<&'static str> {
    if field.contains("extraction_candidates_path") {
        Some("extraction_candidates")
    } else if field.contains("tigerstyle.path") {
        Some("tigerstyle_findings")
    } else if field.contains("external_analysis.report_artifact_path") {
        Some("external_analysis_report_artifact")
    } else if field.contains("external_analysis.report") {
        Some("external_analysis_report")
    } else if field.contains("external_analysis") {
        Some("external_analysis")
    } else if field.contains("scanner_output_path") {
        Some("scanner_output")
    } else if field.contains("fixture_path") {
        Some("tigerstyle_fixture")
    } else if field.contains("repository_root") {
        Some("repository_root")
    } else {
        None
    }
}

fn extract_backtick_path(message: &str) -> Option<String> {
    let (_, rest) = message.split_once('`')?;
    let (path, _) = rest.split_once('`')?;
    if path.is_empty() {
        None
    } else {
        Some(path.to_owned())
    }
}

fn parse_config_lint_kind(value: &str) -> Result<ConfigLintKind> {
    match value {
        "extraction-radar" => Ok(ConfigLintKind::ExtractionRadar),
        "tigerstyle-radar" => Ok(ConfigLintKind::TigerstyleRadar),
        "external-analysis" => Ok(ConfigLintKind::ExternalAnalysis),
        "radar-correlate" => Ok(ConfigLintKind::RadarCorrelate),
        _ => invalid_policy(
            "config_lint.kind",
            format!("unsupported config lint kind `{value}`"),
        ),
    }
}

fn lint_config_file(kind: ConfigLintKind, input_path: &Path) -> Result<()> {
    match kind {
        ConfigLintKind::ExtractionRadar => {
            let config: ExtractionRadarConfigFile = read_json_file(input_path)?;
            validate_extraction_radar_config(&config)?;
            lint_extraction_radar_artifacts(&config)
        }
        ConfigLintKind::TigerstyleRadar => {
            validate_no_stale_tigerstyle_policy_keys(input_path)?;
            let config: TigerstyleRadarConfigFile = read_json_file(input_path)?;
            validate_tigerstyle_radar_config(&config)?;
            lint_tigerstyle_radar_artifacts(&config)
        }
        ConfigLintKind::ExternalAnalysis => {
            let config: ExternalAnalysisConfigFile = read_json_file(input_path)?;
            validate_external_analysis_config(config.clone())?;
            lint_external_analysis_artifacts(config)
        }
        ConfigLintKind::RadarCorrelate => {
            let config: RadarCorrelateConfigFile = read_json_file(input_path)?;
            validate_radar_correlate_config(config.clone())?;
            lint_radar_correlate_artifacts(config)
        }
    }
}

fn validate_extraction_radar_config(config: &ExtractionRadarConfigFile) -> Result<()> {
    validate_non_empty_cli(
        "extraction_radar.scanner_output_path",
        &config.scanner_output_path,
    )?;
    config
        .bounds
        .unwrap_or_else(ExtractionRadarBounds::conservative_default)
        .validate()?;
    config
        .reasoning_bounds
        .unwrap_or_else(RunBounds::conservative_default)
        .validate()?;
    Ok(())
}

fn validate_tigerstyle_radar_config(config: &TigerstyleRadarConfigFile) -> Result<()> {
    validate_tigerstyle_radar_sample(config)
}

fn validate_external_analysis_config(config: ExternalAnalysisConfigFile) -> Result<()> {
    let artifacts_config = external_analysis_artifacts_config(config)?;
    artifacts_config.bounds.validate()?;
    if artifacts_config.max_artifact_bytes == 0 {
        return invalid_policy(
            "external_analysis.max_artifact_bytes",
            "max artifact bytes must be positive",
        );
    }
    Ok(())
}

fn validate_radar_correlate_config(config: RadarCorrelateConfigFile) -> Result<()> {
    let reasoning_bounds = config
        .reasoning_bounds
        .unwrap_or_else(RunBounds::conservative_default);
    reasoning_bounds.validate()?;
    let artifacts_config = radar_correlation_artifacts_config(config)?;
    artifacts_config.bounds.validate()?;
    artifacts_config.external_analysis_bounds.validate()?;
    if artifacts_config.max_artifact_bytes == 0 {
        return invalid_policy(
            "radar_correlation.max_artifact_bytes",
            "max artifact bytes must be positive",
        );
    }
    if artifacts_config.max_dashboard_candidate_ids == 0 {
        return invalid_policy(
            "radar_correlation.max_dashboard_candidate_ids",
            "max dashboard candidate ids must be positive",
        );
    }
    Ok(())
}

fn lint_extraction_radar_artifacts(config: &ExtractionRadarConfigFile) -> Result<()> {
    let bounds = config
        .bounds
        .unwrap_or_else(ExtractionRadarBounds::conservative_default);
    read_extraction_scanner_report(Path::new(&config.scanner_output_path), bounds)?;
    Ok(())
}

fn lint_tigerstyle_radar_artifacts(config: &TigerstyleRadarConfigFile) -> Result<()> {
    validate_existing_path(
        Path::new(&config.repository_root),
        u64::MAX,
        "tigerstyle_radar.repository_root",
    )?;
    if let Some(fixture_path) = &config.fixture_path {
        let bounds = config
            .bounds
            .unwrap_or_else(TigerstyleRadarBounds::conservative_default);
        let policy = config
            .policy
            .clone()
            .unwrap_or_else(TigerstyleThresholdPolicy::smoke);
        read_tigerstyle_fixture_report(Path::new(fixture_path), policy, bounds)?;
    }
    Ok(())
}

fn lint_external_analysis_artifacts(config: ExternalAnalysisConfigFile) -> Result<()> {
    let artifacts_config = external_analysis_artifacts_config(config)?;
    import_external_analysis_artifacts(&artifacts_config)?;
    Ok(())
}

fn lint_radar_correlate_artifacts(config: RadarCorrelateConfigFile) -> Result<()> {
    let artifacts_config = radar_correlation_artifacts_config(config)?;
    validate_artifact_envelope(
        &artifacts_config.extraction_candidates_path,
        artifacts_config.max_artifact_bytes,
        "radar_correlation.extraction_candidates_path",
        Some("changebot.extraction-candidates.v1"),
        Some("extraction-radar"),
    )?;
    for source in &artifacts_config.tigerstyle_findings {
        validate_artifact_envelope(
            &source.path,
            artifacts_config.max_artifact_bytes,
            "radar_correlation.tigerstyle.path",
            Some("changebot.tigerstyle-findings.v1"),
            Some("tigerstyle-radar"),
        )?;
    }
    for source in &artifacts_config.external_analysis {
        lint_radar_external_analysis_source(&source.path, &artifacts_config)?;
    }
    Ok(())
}

fn lint_radar_external_analysis_source(
    path: &Path,
    config: &RadarCorrelationArtifactsConfig,
) -> Result<()> {
    match lint_one_external_analysis_artifact(
        path,
        config.max_artifact_bytes,
        config.external_analysis_bounds,
        "radar_correlation.external_analysis.path",
    ) {
        Ok(()) => Ok(()),
        Err(direct_error) => {
            let report_path = PathBuf::from(path);
            let report: ExternalAnalysisArtifactsReport = read_json_file(&report_path)?;
            if report.command != "external-analysis" {
                return Err(direct_error);
            }
            report.input.bounds.validate()?;
            if report.input.artifact_paths.is_empty() {
                return invalid_policy(
                    "radar_correlation.external_analysis.report_artifact_paths",
                    "external-analysis import report lists no artifact paths",
                );
            }
            if report.input.artifact_count != bounded_u32(report.input.artifact_paths.len())? {
                return invalid_policy(
                    "radar_correlation.external_analysis.report_artifact_count",
                    "declared artifact count does not match artifact paths",
                );
            }
            for artifact_path in &report.input.artifact_paths {
                let resolved = resolve_report_artifact_path(path, artifact_path);
                lint_one_external_analysis_artifact(
                    &resolved,
                    config.max_artifact_bytes,
                    config.external_analysis_bounds,
                    "radar_correlation.external_analysis.report_artifact_path",
                )?;
            }
            Ok(())
        }
    }
}

fn lint_one_external_analysis_artifact(
    path: &Path,
    max_bytes: u32,
    bounds: ExternalAnalysisBounds,
    field: &'static str,
) -> Result<()> {
    validate_artifact_envelope(
        path,
        max_bytes,
        field,
        Some("changebot.external-analysis.v1"),
        None,
    )?;
    let artifact: ExternalAnalysisArtifact = read_json_file(&PathBuf::from(path))?;
    artifact.validate(bounds)?;
    Ok(())
}

fn validate_artifact_envelope(
    path: &Path,
    max_bytes: u32,
    field: &'static str,
    expected_schema: Option<&str>,
    expected_command: Option<&str>,
) -> Result<()> {
    validate_existing_file(path, u64::from(max_bytes), field)?;
    let value: serde_json::Value = read_json_file(&PathBuf::from(path))?;
    if let Some(schema) = expected_schema {
        let actual = value
            .get("schema_version")
            .and_then(serde_json::Value::as_str);
        if actual != Some(schema) {
            return invalid_policy(
                field,
                format!(
                    "artifact kind mismatch at `{}`: expected schema `{schema}`",
                    path.display()
                ),
            );
        }
    }
    if let Some(command) = expected_command {
        let actual = value.get("command").and_then(serde_json::Value::as_str);
        if actual != Some(command) {
            return invalid_policy(
                field,
                format!(
                    "artifact kind mismatch at `{}`: expected command `{command}`",
                    path.display()
                ),
            );
        }
    }
    Ok(())
}

fn validate_existing_path(path: &Path, max_bytes: u64, field: &'static str) -> Result<()> {
    if path.as_os_str().is_empty() {
        return invalid_policy(field, "path is empty");
    }
    let metadata = fs::metadata(path).map_err(|error| changebot_core::Error::InvalidPolicy {
        field,
        reason: format!("path unavailable `{}`: {error}", path.display()),
    })?;
    if metadata.is_file() && metadata.len() > max_bytes {
        return Err(changebot_core::Error::BoundExceeded {
            field,
            actual: u32::MAX,
            max: u32::try_from(max_bytes).unwrap_or(u32::MAX),
        });
    }
    Ok(())
}

fn validate_existing_file(path: &Path, max_bytes: u64, field: &'static str) -> Result<()> {
    validate_existing_path(path, max_bytes, field)?;
    let metadata = fs::metadata(path).map_err(|error| changebot_core::Error::InvalidPolicy {
        field,
        reason: format!("path unavailable `{}`: {error}", path.display()),
    })?;
    if !metadata.is_file() {
        return invalid_policy(field, format!("expected file `{}`", path.display()));
    }
    Ok(())
}

fn resolve_report_artifact_path(report_path: &Path, artifact_path: &str) -> PathBuf {
    let path = PathBuf::from(artifact_path);
    if path.is_absolute() {
        return path;
    }
    report_path
        .parent()
        .map(|parent| parent.join(&path))
        .unwrap_or(path)
}

fn validate_no_stale_tigerstyle_policy_keys(input_path: &Path) -> Result<()> {
    let raw: serde_json::Value = read_json_file(input_path)?;
    let Some(policy) = raw.get("policy").and_then(serde_json::Value::as_object) else {
        return Ok(());
    };
    for stale_key in ["fail_on_error_count", "fail_on_warning_count"] {
        if policy.contains_key(stale_key) {
            return invalid_policy(
                "tigerstyle_radar.policy",
                format!(
                    "stale Tiger Style policy field `{stale_key}`; use `max_error_findings`, `max_warning_findings`, and `fail_on_tool_failure`"
                ),
            );
        }
    }
    Ok(())
}

fn run_report(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let input_path = require_path(&options, "--plan")?;
    let plan: changebot_core::UpdatePlan = read_json_file(&input_path)?;
    let mut details = Vec::with_capacity(plan.groups.len().saturating_add(2));
    details.push(format!(
        "repository={}/{}",
        plan.repository.owner, plan.repository.name
    ));
    details.push(format!("groups={}", plan.groups.len()));
    for group in &plan.groups {
        details.push(format!(
            "branch={} updates={} risk={:?}",
            group.branch_name,
            group.updates.len(),
            group.risk
        ));
    }
    let report = CliReport {
        command: "report".to_owned(),
        status: "ok".to_owned(),
        details,
    };
    to_json(&report)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedOptions<'a> {
    pairs: Vec<(&'a str, &'a str)>,
    flags: Vec<&'a str>,
}

impl ParsedOptions<'_> {
    fn has_flag(&self, name: &str) -> bool {
        self.flags.contains(&name)
    }

    fn has_pair(&self, name: &str) -> bool {
        self.pairs.iter().any(|(key, _value)| *key == name)
    }

    fn path_value(&self, name: &'static str) -> Result<Option<PathBuf>> {
        let Some(value) = self.string_value(name) else {
            return Ok(None);
        };
        if value.is_empty() {
            return invalid_policy(name, "path value must not be empty");
        }
        Ok(Some(PathBuf::from(value)))
    }

    fn u32_value(&self, name: &'static str) -> Result<Option<u32>> {
        let Some(value) = self.string_value(name) else {
            return Ok(None);
        };
        match value.parse::<u32>() {
            Ok(parsed) if parsed > 0 => Ok(Some(parsed)),
            Ok(_) => invalid_policy(name, "numeric value must be positive"),
            Err(error) => invalid_policy(name, format!("invalid numeric value: {error}")),
        }
    }

    fn u64_value(&self, name: &'static str) -> Result<Option<u64>> {
        let Some(value) = self.string_value(name) else {
            return Ok(None);
        };
        match value.parse::<u64>() {
            Ok(parsed) if parsed > 0 => Ok(Some(parsed)),
            Ok(_) => invalid_policy(name, "numeric value must be positive"),
            Err(error) => invalid_policy(name, format!("invalid numeric value: {error}")),
        }
    }

    fn string_value(&self, name: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find_map(|(key, value)| if *key == name { Some(*value) } else { None })
    }
}

fn parse_options(args: &[String]) -> Result<ParsedOptions<'_>> {
    validate_arg_count(args)?;
    let mut pairs = Vec::new();
    let mut flags = Vec::new();
    let mut index = 0usize;
    while index < args.len() {
        let Some(arg) = args.get(index).map(String::as_str) else {
            return invalid_policy("argument", "missing option");
        };
        if !arg.starts_with("--") {
            return invalid_policy("argument", format!("expected option, got `{arg}`"));
        }
        let next_index = index.saturating_add(1);
        let has_value = next_index < args.len()
            && args
                .get(next_index)
                .is_some_and(|value| !value.starts_with("--"));
        if has_value {
            let Some(value) = args.get(next_index).map(String::as_str) else {
                return invalid_policy("argument", "missing option value");
            };
            pairs.push((arg, value));
            index = index.saturating_add(2);
        } else {
            flags.push(arg);
            index = index.saturating_add(1);
        }
    }
    Ok(ParsedOptions { pairs, flags })
}

fn read_json_file<T>(path: &Path) -> Result<T>
where
    T: for<'de> Deserialize<'de>,
{
    let metadata = fs::metadata(path).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "input_file",
        reason: error.to_string(),
    })?;
    if metadata.len() > MAX_INPUT_FILE_BYTES {
        return Err(changebot_core::Error::BoundExceeded {
            field: "input_file_bytes",
            actual: u32::MAX,
            max: u32::try_from(MAX_INPUT_FILE_BYTES).unwrap_or(u32::MAX),
        });
    }
    let content =
        fs::read_to_string(path).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "input_file",
            reason: error.to_string(),
        })?;
    serde_json::from_str(&content).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "input_json",
        reason: error.to_string(),
    })
}

fn write_json_file<T>(path: &Path, value: &T) -> Result<()>
where
    T: Serialize,
{
    let content = to_json(value)?;
    write_bounded_text_file(path, "output_file", &content)
}

fn write_bounded_text_file(path: &Path, field: &'static str, content: &str) -> Result<()> {
    if content.len() > MAX_OUTPUT_FILE_BYTES {
        return Err(changebot_core::Error::BoundExceeded {
            field: "output_file_bytes",
            actual: u32::try_from(content.len()).unwrap_or(u32::MAX),
            max: u32::try_from(MAX_OUTPUT_FILE_BYTES).unwrap_or(u32::MAX),
        });
    }
    fs::write(path, content).map_err(|error| changebot_core::Error::InvalidPolicy {
        field,
        reason: error.to_string(),
    })
}

fn rest_args(args: &[String]) -> Result<&[String]> {
    args.get(1..).ok_or(changebot_core::Error::InvalidPolicy {
        field: "argument",
        reason: "missing command arguments".to_owned(),
    })
}

fn require_path(options: &ParsedOptions<'_>, name: &'static str) -> Result<PathBuf> {
    match options.path_value(name)? {
        Some(path) => Ok(path),
        None => invalid_policy(name, "required path option is missing"),
    }
}

fn require_string<'a>(options: &'a ParsedOptions<'_>, name: &'static str) -> Result<&'a str> {
    match options.string_value(name) {
        Some(value) if !value.is_empty() => Ok(value),
        Some(_) => invalid_policy(name, "required string option must not be empty"),
        None => invalid_policy(name, "required string option is missing"),
    }
}

fn read_optional_operator_config(options: &ParsedOptions<'_>) -> Result<Option<OperatorConfig>> {
    let Some(path) = options.path_value("--config")? else {
        return Ok(None);
    };
    let config: OperatorConfig = read_json_file(&path)?;
    validate_operator_config(&config)?;
    Ok(Some(config))
}

fn validate_operator_config(config: &OperatorConfig) -> Result<()> {
    config.bounds.validate()?;
    config
        .update_policy
        .validate_against_capabilities(config.forge_capabilities)?;
    if config.update_policy.required_checks.is_empty() {
        return invalid_policy(
            "required_checks",
            "at least one verification command is required",
        );
    }
    validate_provider_publication_policy(&config.publication)?;
    validate_reasoning_operator_policy(config.bounds, &config.reasoning)?;
    if config.review.tone.is_empty() {
        return invalid_policy("review.tone", "review tone must not be empty");
    }
    if config.review.min_confidence_to_comment > 100 {
        return invalid_policy(
            "review.min_confidence_to_comment",
            "confidence threshold must be between 0 and 100",
        );
    }
    if config.grouping.max_updates_per_change_request == 0 {
        return invalid_policy(
            "grouping.max_updates_per_change_request",
            "max updates per change request must be positive",
        );
    }
    if config.grouping.max_updates_per_change_request > config.bounds.max_update_batch_size {
        return invalid_policy(
            "grouping.max_updates_per_change_request",
            "grouping limit must not exceed max_update_batch_size",
        );
    }
    if config.grouping.separate_security_updates != config.update_policy.isolate_security_updates {
        return invalid_policy(
            "grouping.separate_security_updates",
            "grouping and update policy must agree on security update isolation",
        );
    }
    validate_review_schedule_policy(config)?;
    Ok(())
}

fn validate_reasoning_operator_policy(
    bounds: RunBounds,
    policy: &ReasoningOperatorPolicy,
) -> Result<()> {
    let _ = reasoning_cli_config_from_policy(bounds, policy)?;
    Ok(())
}

fn reasoning_cli_config_from_policy(
    bounds: RunBounds,
    policy: &ReasoningOperatorPolicy,
) -> Result<ReasoningCliConfig> {
    let mut config = ReasoningCliConfig::default_for_bounds(bounds);
    apply_reasoning_operator_policy(&mut config, policy)?;
    config.validate()?;
    Ok(config)
}

fn apply_reasoning_operator_policy(
    config: &mut ReasoningCliConfig,
    policy: &ReasoningOperatorPolicy,
) -> Result<()> {
    config.binary = policy.binary.clone();
    config.command_template = ReasoningCliProfile::parse(&policy.cli)?.command_template();
    config.model = policy.model.clone();
    config.provider = policy.provider.clone();
    config.toolsets = policy.toolsets.clone();
    if let Some(timeout_secs) = policy.timeout_secs {
        config.timeout_secs = timeout_secs;
    }
    if let Some(max_stdout_bytes) = policy.max_stdout_bytes {
        config.max_stdout_bytes = max_stdout_bytes;
    }
    if let Some(max_stderr_bytes) = policy.max_stderr_bytes {
        config.max_stderr_bytes = max_stderr_bytes;
    }
    Ok(())
}

fn validate_review_schedule_policy(config: &OperatorConfig) -> Result<()> {
    if !config.schedule.enabled {
        if !config.schedule.repositories.is_empty() {
            return invalid_policy(
                "schedule.repositories",
                "disabled review schedule must not include repositories",
            );
        }
        return Ok(());
    }
    if config.schedule.max_runs_per_invocation == 0 {
        return invalid_policy(
            "schedule.max_runs_per_invocation",
            "max runs per invocation must be positive",
        );
    }
    if config.schedule.max_runs_per_invocation > config.bounds.max_queued_change_requests {
        return invalid_policy(
            "schedule.max_runs_per_invocation",
            "max runs per invocation must not exceed max_queued_change_requests",
        );
    }
    validate_review_schedule_fail_on_policy(
        "schedule.summary_fail_on",
        &config.schedule.summary_fail_on,
    )?;
    if config.schedule.repositories.is_empty() {
        return invalid_policy(
            "schedule.repositories",
            "enabled review schedule requires at least one repository",
        );
    }
    if config.schedule.repositories.len() > config.bounds.max_repositories as usize {
        return Err(changebot_core::Error::BoundExceeded {
            field: "schedule.repositories",
            actual: bounded_u32(config.schedule.repositories.len())?,
            max: config.bounds.max_repositories,
        });
    }
    for repository in &config.schedule.repositories {
        let provider_config = scheduled_provider_config(repository)?;
        if let Some(reasoning) = repository.reasoning.as_ref() {
            validate_reasoning_operator_policy(config.bounds, reasoning)?;
        }
        validate_review_schedule_fail_on_policy(
            "schedule.repositories.summary_fail_on",
            &repository.summary_fail_on,
        )?;
        match repository.provider {
            ProviderKind::Forgejo | ProviderKind::Gitea => {
                if repository.github.is_some() {
                    return invalid_policy(
                        "schedule.repositories.github",
                        "Forgejo/Gitea schedule entries must not include GitHub config",
                    );
                }
                validate_provider_publication_config("publication.forgejo", provider_config)?;
            }
            ProviderKind::GitHub => {
                if repository.forgejo.is_some() {
                    return invalid_policy(
                        "schedule.repositories.forgejo",
                        "GitHub schedule entries must not include Forgejo config",
                    );
                }
                validate_provider_publication_config("publication.github", provider_config)?;
            }
        }
        if repository.change_requests.is_empty() && !repository.discover_open_change_requests {
            return invalid_policy(
                "schedule.change_requests",
                "scheduled repository requires at least one change request or enabled open-change-request discovery",
            );
        }
        if repository.discover_open_change_requests {
            if repository.discovery_limit == 0 {
                return invalid_policy(
                    "schedule.discovery_limit",
                    "enabled discovery requires a positive discovery limit",
                );
            }
            if repository.discovery_limit > config.bounds.max_queued_change_requests {
                return invalid_policy(
                    "schedule.discovery_limit",
                    "discovery limit must not exceed max_queued_change_requests",
                );
            }
            if let Some(base_branch) = repository.discovery_base_branch.as_ref() {
                validate_non_empty_cli("schedule.discovery_base_branch", base_branch)?;
            }
        } else if repository.discovery_limit != 0 || repository.discovery_base_branch.is_some() {
            return invalid_policy(
                "schedule.discovery",
                "disabled discovery must not include discovery limit or base branch override",
            );
        }
    }
    Ok(())
}

fn validate_review_schedule_fail_on_policy(
    field: &'static str,
    raw_selectors: &[String],
) -> Result<()> {
    let mut selectors = Vec::new();
    for raw_selector in raw_selectors {
        push_review_schedule_fail_on_selector(&mut selectors, field, raw_selector)?;
    }
    Ok(())
}

fn validate_provider_publication_policy(policy: &ProviderPublicationPolicy) -> Result<()> {
    if !policy.enabled {
        if policy.provider.is_some() || policy.forgejo.is_some() || policy.github.is_some() {
            return invalid_policy(
                "publication",
                "disabled publication must not include provider configuration",
            );
        }
        return Ok(());
    }

    let Some(provider) = policy.provider else {
        return invalid_policy(
            "publication.provider",
            "enabled publication requires a provider",
        );
    };
    let config = require_provider_config(policy, provider)?;
    match provider {
        ProviderKind::Forgejo | ProviderKind::Gitea => {
            validate_provider_publication_config("publication.forgejo", config)
        }
        ProviderKind::GitHub => validate_provider_publication_config("publication.github", config),
    }
}

fn validate_provider_publication_config(
    field_prefix: &'static str,
    config: &ForgejoPublicationConfig,
) -> Result<()> {
    validate_non_empty_cli(api_base_url_field(field_prefix), &config.api_base_url)?;
    if !config.api_base_url.starts_with("https://") {
        return invalid_policy(
            api_base_url_field(field_prefix),
            "API base URL must start with https://",
        );
    }
    if config.api_base_url.contains('?') || config.api_base_url.contains('#') {
        return invalid_policy(
            api_base_url_field(field_prefix),
            "API base URL must not include query or fragment",
        );
    }
    validate_url_segment_cli(owner_field(field_prefix), &config.owner)?;
    validate_url_segment_cli(repository_field(field_prefix), &config.repository)?;
    validate_non_empty_cli(base_branch_field(field_prefix), &config.base_branch)?;
    validate_non_empty_cli(head_branch_field(field_prefix), &config.head_branch)?;
    validate_non_empty_cli(token_env_field(field_prefix), &config.token_env)?;
    if config.max_response_bytes == 0 {
        return invalid_policy(
            max_response_bytes_field(field_prefix),
            "max response bytes must be positive",
        );
    }
    Ok(())
}

fn api_base_url_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.api_base_url",
        _ => "publication.forgejo.api_base_url",
    }
}

fn owner_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.owner",
        _ => "publication.forgejo.owner",
    }
}

fn repository_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.repository",
        _ => "publication.forgejo.repository",
    }
}

fn base_branch_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.base_branch",
        _ => "publication.forgejo.base_branch",
    }
}

fn head_branch_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.head_branch",
        _ => "publication.forgejo.head_branch",
    }
}

fn token_env_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.token_env",
        _ => "publication.forgejo.token_env",
    }
}

fn max_response_bytes_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.max_response_bytes",
        _ => "publication.forgejo.max_response_bytes",
    }
}

fn validate_url_segment_cli(field: &'static str, value: &str) -> Result<()> {
    validate_non_empty_cli(field, value)?;
    if value.contains('/') || value.contains('?') || value.contains('#') {
        return invalid_policy(field, "must be a single URL path segment");
    }
    Ok(())
}

fn validate_non_empty_cli(field: &'static str, value: &str) -> Result<()> {
    if value.trim() != value || value.is_empty() {
        return invalid_policy(field, "must be non-empty without surrounding whitespace");
    }
    Ok(())
}

fn default_update_policy() -> UpdatePolicy {
    UpdatePolicy {
        publication_mode: PublicationMode::PatchSeries,
        require_hermes_for_major: true,
        isolate_security_updates: true,
        required_checks: vec![CheckCommand {
            command: "cargo check --workspace --all-targets".to_owned(),
        }],
    }
}

fn default_forge_capabilities() -> ForgeCapabilities {
    ForgeCapabilities::plain_git()
}

pub fn default_repository() -> RepositoryRef {
    RepositoryRef {
        forge: ForgeKind::PlainGit,
        owner: "local".to_owned(),
        name: "repository".to_owned(),
        default_branch: BranchName {
            value: "main".to_owned(),
        },
    }
}

fn validate_arg_count(args: &[String]) -> Result<()> {
    if args.len() > MAX_CLI_ARGS {
        return Err(changebot_core::Error::BoundExceeded {
            field: "cli_args",
            actual: bounded_u32(args.len())?,
            max: u32::try_from(MAX_CLI_ARGS).unwrap_or(u32::MAX),
        });
    }
    Ok(())
}

fn bounded_u32(value: usize) -> Result<u32> {
    u32::try_from(value).map_err(|_error| changebot_core::Error::BoundExceeded {
        field: "usize_to_u32",
        actual: u32::MAX,
        max: u32::MAX,
    })
}

fn checked_add_u32(left: u32, right: u32) -> Result<u32> {
    left.checked_add(right)
        .ok_or(changebot_core::Error::BoundExceeded {
            field: "u32_add",
            actual: u32::MAX,
            max: u32::MAX,
        })
}

fn to_json<T>(value: &T) -> Result<String>
where
    T: Serialize,
{
    serde_json::to_string_pretty(value).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "json_output",
        reason: error.to_string(),
    })
}

fn invalid_policy<T>(field: &'static str, reason: impl Into<String>) -> Result<T> {
    Err(changebot_core::Error::InvalidPolicy {
        field,
        reason: reason.into(),
    })
}

fn version_text() -> String {
    format!("changebot {}", env!("CARGO_PKG_VERSION"))
}

fn pipeline_help_text() -> String {
    "changebot pipeline commands:\n  pipeline sample --output-dir <dir> [--run]\n  pipeline lint --manifest <pipeline-manifest.json> [--output <report.json>]\n  pipeline run --manifest <pipeline-manifest.json> [--resume] [--output <report.json>] [--junit-output <report.xml>] [--sarif-output <report.sarif>]\n  pipeline summarize --input <pipeline-run-report.json> [--format <text|json>] [--output <summary>]\n  pipeline sarif --input <pipeline-run-report.json> [--output <report.sarif>]"
        .to_owned()
}

fn config_help_text() -> String {
    "changebot config commands:\n  config --input <operator-config.json>\n  config lint --input <config.json> --kind <extraction-radar|tigerstyle-radar|external-analysis|radar-correlate> [--output <report.json>]"
        .to_owned()
}

fn help_text() -> String {
    "changebot commands:\n  scan --root <path> [--max-depth N] [--max-manifests N]\n  plan --input <plan-input.json> [--config <operator-config.json>]\n  apply --plan <plan.json> (--dry-run | --execute) [--root <path>] [--isolated-worktree <path>] [--base-ref <ref>] [--keep-worktree] [--push-remote <remote>]\n  publish --execution-report <apply-output.json> --config <operator-config.json> (--dry-run | --execute)\n  orchestrate --plan-input <plan-input.json> --config <operator-config.json> --state-dir <dir> --root <path> (--dry-run | --execute) [--scan-root <path>] [--isolated-worktree <path>] [--base-ref <ref>] [--keep-worktree] [--push-remote <remote>] [--hermes-dry-run | --hermes-execute] [--publish-dry-run | --publish-execute]\n  review-fetch --config <operator-config.json> --change-request <id> [--output <review-input.json>] [--observed-at-unix-ms <ms>]\n  review-orchestrate --config <operator-config.json> --state-dir <dir> (--input <review-input.json> | --change-request <id>) [--observed-at-unix-ms <ms>] [--hermes-dry-run | --hermes-execute] [--publish-dry-run | --publish-execute]\n  extraction-radar --config <extraction-radar-config.json> --state-dir <dir> [--hermes-dry-run | --hermes-execute]\n  tigerstyle-radar --config <tigerstyle-radar-config.json> --state-dir <dir> [--hermes-dry-run | --hermes-execute]\n  tigerstyle-radar sample --repository-root <path> [--fixture-path <tigerstyle-report.json>] [--profile <Smoke|BoundaryFirst|InventoryOnly|HardGate>] [--max-error-findings N] [--max-warning-findings N] [--fail-on-tool-failure] [--output <tigerstyle-radar-config.json>]\n  radar-correlate --config <radar-correlation-config.json> --state-dir <dir>\n  radar-correlate sample --extraction-candidates <extraction-candidates.json> --tigerstyle-findings <tigerstyle-findings.json> [--tigerstyle-repository-id <id>] [--external-analysis <artifact-or-report.json>] [--output <radar-correlation-config.json>]\n  radar-demo --output-dir <dir> [--run]\n  pipeline sample --output-dir <dir> [--run]\n  pipeline lint --manifest <pipeline-manifest.json> [--output <report.json>]\n  pipeline run --manifest <pipeline-manifest.json> [--output <report.json>] [--resume] [--junit-output <report.xml>]\n  pipeline summarize --input <pipeline-run-report.json> [--format json|text] [--output <summary>]\n  pipeline sarif --input <config-lint|pipeline-lint|pipeline-run-report.json> [--output <report.sarif>]\n  external-analysis --config <external-analysis-config.json> --state-dir <dir>\n  external-analysis wrap-vericoder --trajectory <record.json> --trajectory-digest sha256:<digest> --repository-id <id> --output <artifact.json> [--selected-text-digest sha256:<digest>]\n  config lint --kind <extraction-radar|tigerstyle-radar|external-analysis|radar-correlate> --input <config.json> [--output <report.json>]\n  review-schedule --config <operator-config.json> --state-dir <dir> (--dry-run | --execute) [--observed-at-unix-ms <ms>] [--hermes-dry-run | --hermes-execute] [--publish-dry-run | --publish-execute]\n  review-schedule summarize --state-dir <dir> [--config <operator-config.json>] [--format json|text] [--fail-on <selector>[,<selector>...]]\n  review-schedule status --state-dir <dir> [--config <operator-config.json>] [--format json|text] [--fail-on <selector>[,<selector>...]]\n  review --input <review-input.json> (--dry-run | --hermes-dry-run | --hermes-execute | --publish-dry-run | --publish-execute) [--config <operator-config.json>]\n  hermes --request <hermes-request.json> [--config <operator-config.json>] (--dry-run | --execute) [--binary hermes|./clankers] [--cli hermes|clankers] [--model <model>] [--provider <provider>] [--toolsets <toolsets>]\n  config --input <operator-config.json>\n  report --plan <plan.json>"
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use changebot_core::{
        ChangeRequestRef, DependencyName, DiffFileObservation, DiffObservation, Ecosystem,
        LineRange, ReviewFinding, ReviewFindingSource, ReviewInlineAnchor, ReviewInlineSide,
        ReviewPolicy, ReviewSeverity, RiskLevel, UpdateKind, VersionText,
    };
    use changebot_std::{
        CommandExecutionPhase, CommandExecutionResult, CommandExecutionRunStatus,
        CommandExecutionStatus, ExecutableCommand, PhasedCommandExecutionResult,
        PreflightCheckStatus, PreflightStatus, PreparedChangeRequestDraft, PreparedGitCommit,
        PreparedGitPush, WorkspaceMutationSummary, WorkspacePreflightCheck,
        WorkspacePreflightReport,
    };

    fn string_args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    fn sample_operator_config() -> OperatorConfig {
        OperatorConfig {
            bounds: RunBounds::conservative_default(),
            update_policy: default_update_policy(),
            forge_capabilities: ForgeCapabilities::plain_git(),
            publication: ProviderPublicationPolicy {
                enabled: false,
                provider: None,
                forgejo: None,
                github: None,
            },
            reasoning: default_reasoning_policy(),
            review: ReviewOperatorPolicy {
                tone: "concise, evidence-backed, forge-neutral".to_owned(),
                min_confidence_to_comment: 80,
                escalate_on_low_confidence: true,
            },
            grouping: GroupingPolicy {
                separate_security_updates: true,
                max_updates_per_change_request: 4,
            },
            schedule: ReviewSchedulePolicy::default(),
        }
    }

    fn sample_candidate() -> UpdateCandidate {
        UpdateCandidate {
            dependency: DependencyName {
                value: "serde".to_owned(),
            },
            ecosystem: Ecosystem::Cargo,
            manifest_path: "Cargo.toml".to_owned(),
            current_version: VersionText {
                value: "1.0.0".to_owned(),
            },
            target_version: VersionText {
                value: "1.0.1".to_owned(),
            },
            update_kind: UpdateKind::Patch,
            risk: RiskLevel::Low,
        }
    }

    fn sample_major_candidate() -> UpdateCandidate {
        let mut candidate = sample_candidate();
        candidate.target_version = VersionText {
            value: "2.0.0".to_owned(),
        };
        candidate.update_kind = UpdateKind::Major;
        candidate.risk = RiskLevel::High;
        candidate
    }

    fn sample_plan_input_file() -> PlanInputFile {
        PlanInputFile {
            repository: default_repository(),
            candidates: vec![sample_candidate()],
            policy: None,
            forge_capabilities: None,
            observed_at_unix_ms: 1,
        }
    }

    fn sample_operator_stint(
        dirty_state: DirtyState,
        budget_decision: BudgetDecision,
    ) -> OperatorStint {
        let verification_receipt = SideEffectReceipt {
            id: "verify-core".to_owned(),
            kind: SideEffectKind::Verification,
            status: ReceiptStatus::Success,
            evidence: vec![changebot_core::ReceiptEvidence::CommandStatus {
                command_summary: "cargo test -p changebot-core".to_owned(),
                exit_code: 0,
            }],
            artifacts: Vec::new(),
            reason_code: None,
        };
        let commit_receipt = SideEffectReceipt {
            id: "commit".to_owned(),
            kind: SideEffectKind::GitCommit,
            status: ReceiptStatus::Success,
            evidence: vec![changebot_core::ReceiptEvidence::CommitHash {
                hash: "abc123".to_owned(),
            }],
            artifacts: Vec::new(),
            reason_code: None,
        };
        OperatorStint {
            id: "stint-test".to_owned(),
            objective: "persist operator stint artifacts".to_owned(),
            workflow: changebot_core::WorkflowKind::CodeReview,
            repository: changebot_core::RepoResumePacket {
                repository: default_repository(),
                branch: "main".to_owned(),
                head_ref: Some("abc123".to_owned()),
                dirty_state,
                active_openspec_changes: vec![changebot_core::OpenSpecChangeSummary {
                    name: "add-operator-stint-operability".to_owned(),
                    done_tasks: 4,
                    todo_tasks: 6,
                    in_progress_tasks: 0,
                }],
                latest_dashboard_artifacts: Vec::new(),
            },
            budget: changebot_core::BudgetState {
                tool_calls_used: 4,
                max_tool_calls: 64,
                context_bytes_used: 1024,
                max_context_bytes: 65_536,
                decision: budget_decision,
                reason_code: None,
            },
            receipts: vec![verification_receipt.clone(), commit_receipt],
            delegation_receipts: Vec::new(),
            verified_commit: Some(VerifiedCommitReceipt {
                status: ReceiptStatus::Success,
                commit_hash: Some("abc123".to_owned()),
                pushed_remote: None,
                pushed_ref: None,
                verification_receipts: vec![verification_receipt],
            }),
            post_run_review: Some(PostRunReviewSummary {
                outcome: StintOutcome::Completed,
                changed_summary: "wrote operator artifacts".to_owned(),
                verification_summary: "tests passed".to_owned(),
                dirty_state,
                commit_status: ReceiptStatus::Success,
                push_status: ReceiptStatus::Pending,
                next_step: "continue artifact status integration because receipts are persisted"
                    .to_owned(),
                reason_code: None,
                policy_suggestions: Vec::new(),
            }),
        }
    }

    fn sample_reasoning_request() -> HermesRequest {
        HermesRequest {
            purpose: changebot_core::HermesPurpose::AssessUpdateRisk,
            prompt: "assess serde update risk".to_owned(),
            context: "serde 1.0.0 to 2.0.0".to_owned(),
            response_schema: "RiskAssessment".to_owned(),
            max_context_bytes: 1024,
            max_attempts: 1,
        }
    }

    fn sample_review_input() -> CodeReviewInput {
        CodeReviewInput {
            repository: default_repository(),
            change_request: ChangeRequestRef {
                id: "cr-7".to_owned(),
                title: "tighten review path".to_owned(),
                source_branch: "feature/review".to_owned(),
                target_branch: "main".to_owned(),
            },
            diff: DiffObservation {
                files: vec![DiffFileObservation {
                    path: "src/lib.rs".to_owned(),
                    hunks: 2,
                    added_lines: 8,
                    deleted_lines: 1,
                    bytes: 512,
                    inline_anchors: vec![ReviewInlineAnchor {
                        commit_id: "abc123".to_owned(),
                        file_path: "src/lib.rs".to_owned(),
                        line: 3,
                        side: ReviewInlineSide::Right,
                        start_line: None,
                        start_side: None,
                    }],
                }],
                total_hunks: 2,
                total_added_lines: 8,
                total_deleted_lines: 1,
                total_bytes: 512,
            },
            deterministic_findings: vec![ReviewFinding {
                source: ReviewFindingSource::Deterministic,
                severity: ReviewSeverity::Warning,
                category: "bounds".to_owned(),
                message: "Preserve explicit output bounds.".to_owned(),
                file_path: Some("src/lib.rs".to_owned()),
                line_range: Some(LineRange { start: 3, end: 3 }),
                confidence: 95,
                suggested_remediation: Some("Keep the cap close to the write.".to_owned()),
            }],
            ci_failures: Vec::new(),
            policy: ReviewPolicy {
                publish_inline_comments: true,
                allow_summary_fallback: true,
                request_hermes_for_complex_diff: true,
                min_comment_confidence: 80,
                max_repair_attempts: 1,
            },
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::full_review_forge(),
            observed_at_unix_ms: 1,
        }
    }

    fn sample_forgejo_review_input() -> CodeReviewInput {
        let mut input = sample_review_input();
        input.repository = RepositoryRef {
            forge: ForgeKind::Forgejo,
            owner: "acme".to_owned(),
            name: "project".to_owned(),
            default_branch: BranchName {
                value: "main".to_owned(),
            },
        };
        input.change_request.id = "7".to_owned();
        input
    }

    #[test]
    fn inline_anchor_coverage_report_counts_anchors_by_side() -> Result<()> {
        let mut input = sample_review_input();
        let file =
            input
                .diff
                .files
                .first_mut()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.diff.files",
                    reason: "missing sample file".to_owned(),
                })?;
        file.inline_anchors.push(ReviewInlineAnchor {
            commit_id: "abc123".to_owned(),
            file_path: "src/lib.rs".to_owned(),
            line: 2,
            side: ReviewInlineSide::Left,
            start_line: None,
            start_side: None,
        });

        let report = inline_anchor_coverage_report("test", &input)?;
        let file_report =
            report
                .files
                .first()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.coverage.files",
                    reason: "missing coverage file".to_owned(),
                })?;
        assert_eq!(report.total_anchor_count, 2);
        assert_eq!(report.left_anchor_count, 1);
        assert_eq!(report.right_anchor_count, 1);
        assert_eq!(report.files_with_anchors, 1);
        assert_eq!(file_report.left_anchor_count, 1);
        assert_eq!(file_report.right_anchor_count, 1);
        Ok(())
    }

    fn sample_enabled_publication_config() -> OperatorConfig {
        let mut config = sample_operator_config();
        config.forge_capabilities = ForgeCapabilities::full_review_forge();
        config.update_policy.publication_mode = PublicationMode::DraftChangeRequest;
        config.publication = ProviderPublicationPolicy {
            enabled: true,
            provider: Some(ProviderKind::Forgejo),
            forgejo: Some(ForgejoPublicationConfig {
                api_base_url: "https://forge.example".to_owned(),
                owner: "acme".to_owned(),
                repository: "project".to_owned(),
                base_branch: "main".to_owned(),
                head_branch: "changebot/update".to_owned(),
                token_env: "CHANGEBOT_FORGEJO_TOKEN_NOT_SET".to_owned(),
                max_response_bytes: 16384,
            }),
            github: None,
        };
        config
    }

    fn successful_apply_report() -> ApplyReport {
        ApplyReport {
            command: "apply".to_owned(),
            mode: "execute".to_owned(),
            effect_count: 1,
            effects: Vec::new(),
            execution_plan: CommandExecutionPlan {
                preflight: WorkspacePreflightReport {
                    status: PreflightStatus::Ready,
                    root: "/tmp/changebot-test".to_owned(),
                    command_count: 1,
                    mutating_command_count: 1,
                    checks: vec![WorkspacePreflightCheck {
                        name: "git_available".to_owned(),
                        status: PreflightCheckStatus::Pass,
                        detail: "git found".to_owned(),
                    }],
                },
                setup_commands: Vec::new(),
                effects: Vec::new(),
                cleanup_commands: Vec::new(),
                isolation: None,
                git_push: None,
            },
            execution_report: Some(CommandExecutionReport {
                status: CommandExecutionRunStatus::Succeeded,
                preflight: WorkspacePreflightReport {
                    status: PreflightStatus::Ready,
                    root: "/tmp/changebot-test".to_owned(),
                    command_count: 1,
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
                        command: ExecutableCommand {
                            program: "cargo".to_owned(),
                            args: vec!["check".to_owned()],
                            working_directory: "/tmp/changebot-test".to_owned(),
                            description: "run checks on `changebot/update`".to_owned(),
                            mutates_workspace: false,
                        },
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
                    pushed_ref: Some(PreparedGitPush {
                        remote: "origin".to_owned(),
                        ref_name: "refs/heads/changebot/update".to_owned(),
                        commit_id: "abc123".to_owned(),
                        stdout_bytes: 0,
                        stderr_bytes: 0,
                    }),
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
                    pushed_ref: Some("refs/heads/changebot/update".to_owned()),
                }],
            }),
        }
    }

    fn write_temp_json<T: Serialize>(name: &str, value: &T) -> Result<PathBuf> {
        let path = std::env::temp_dir().join(name);
        fs::write(&path, to_json(value)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        Ok(path)
    }

    fn sample_schedule_config() -> OperatorConfig {
        let mut config = sample_operator_config();
        config.forge_capabilities = ForgeCapabilities::full_review_forge();
        config.update_policy.publication_mode = PublicationMode::DraftChangeRequest;
        config.schedule = ReviewSchedulePolicy {
            enabled: true,
            max_runs_per_invocation: 1,
            retention_run_count: 2,
            summary_fail_on: vec!["failed".to_owned()],
            repositories: vec![ScheduledReviewRepository {
                provider: ProviderKind::GitHub,
                forgejo: None,
                github: Some(ForgejoPublicationConfig {
                    api_base_url: "https://api.github.com".to_owned(),
                    owner: "acme".to_owned(),
                    repository: "project".to_owned(),
                    base_branch: "main".to_owned(),
                    head_branch: "changebot/update".to_owned(),
                    token_env: "CHANGEBOT_GITHUB_TOKEN_NOT_SET".to_owned(),
                    max_response_bytes: 16384,
                }),
                reasoning: None,
                summary_fail_on: Vec::new(),
                discover_open_change_requests: false,
                discovery_base_branch: None,
                discovery_limit: 0,
                change_requests: vec!["7".to_owned(), "8".to_owned()],
            }],
        };
        config
    }

    #[test]
    fn help_lists_cron_safe_commands() -> Result<()> {
        let output = run_cli(&string_args(&["help"]))?;
        assert!(output.contains("scan --root"));
        assert!(output.contains("apply --plan"));
        assert!(output.contains("orchestrate --plan-input"));
        assert!(output.contains("review-fetch --config"));
        assert!(output.contains("review-orchestrate --config"));
        assert!(output.contains("extraction-radar --config"));
        assert!(output.contains("tigerstyle-radar --config"));
        assert!(output.contains("tigerstyle-radar sample"));
        assert!(output.contains("radar-correlate --config"));
        assert!(output.contains("radar-correlate sample"));
        assert!(output.contains("radar-demo --output-dir"));
        assert!(output.contains("pipeline sample --output-dir"));
        assert!(output.contains("external-analysis --config"));
        assert!(output.contains("external-analysis wrap-vericoder"));
        assert!(output.contains("review-schedule --config"));
        assert!(output.contains("review --input"));
        assert!(output.contains("hermes --request"));
        Ok(())
    }

    #[test]
    fn version_and_nested_help_are_operator_discoverable() -> Result<()> {
        let version = run_cli(&string_args(&["--version"]))?;
        assert!(version.starts_with("changebot "));

        let pipeline_help = run_cli(&string_args(&["pipeline", "--help"]))?;
        assert!(pipeline_help.contains("pipeline run --manifest"));

        let config_help = run_cli(&string_args(&["config", "--help"]))?;
        assert!(config_help.contains("config lint --input"));
        Ok(())
    }

    #[test]
    fn pipeline_without_subcommand_prints_nested_help() -> Result<()> {
        let output = run_cli(&string_args(&["pipeline"]))?;
        assert!(output.contains("changebot pipeline commands:"));
        Ok(())
    }

    #[test]
    fn unknown_top_level_option_fails_closed() {
        let result = run_cli(&string_args(&["--versoin"]));
        assert!(result.is_err(), "unknown option should fail");
        let error = result
            .err()
            .map(|error| error.to_string())
            .unwrap_or_default();
        assert!(error.contains("unsupported command `--versoin`"));
    }

    #[test]
    fn external_analysis_import_writes_report_only_artifacts() -> Result<()> {
        let state_dir = std::env::temp_dir().join("changebot-external-analysis-state");
        let artifact_path = std::env::temp_dir().join("changebot-external-analysis-artifact.json");
        let config_path = std::env::temp_dir().join("changebot-external-analysis-config.json");
        let _ = fs::remove_dir_all(&state_dir);
        let artifact = sample_external_analysis_artifact_json("VericoderMvp");
        fs::write(&artifact_path, artifact.to_string()).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_external_analysis_artifact",
                reason: error.to_string(),
            }
        })?;
        let config = serde_json::json!({
            "artifact_paths": [artifact_path.display().to_string()],
            "max_artifact_bytes": 65536
        });
        fs::write(&config_path, config.to_string()).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_external_analysis_config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "external-analysis",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;

        let report_path = state_dir.join("external-analysis-report.json");
        let input_path = state_dir.join("external-analysis-input.json");
        let report: serde_json::Value = read_json_file(&report_path)?;
        let _ = fs::remove_file(&artifact_path);
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);
        assert!(output.contains("\"command\": \"external-analysis\""));
        assert!(output.contains("\"accepted_count\": 1"));
        assert!(input_path.is_file() || output.contains("external-analysis-input.json"));
        assert_eq!(report.get("accepted_count"), Some(&serde_json::json!(1)));
        assert_eq!(report.get("observation_count"), Some(&serde_json::json!(1)));
        assert_eq!(report.get("diagnostic_count"), Some(&serde_json::json!(1)));
        assert_eq!(report.get("unsupported_count"), Some(&serde_json::json!(0)));
        Ok(())
    }

    #[test]
    fn external_analysis_import_rejects_unsupported_tool_kind() -> Result<()> {
        let state_dir = std::env::temp_dir().join("changebot-external-analysis-invalid-state");
        let artifact_path =
            std::env::temp_dir().join("changebot-external-analysis-invalid-artifact.json");
        let config_path =
            std::env::temp_dir().join("changebot-external-analysis-invalid-config.json");
        let _ = fs::remove_dir_all(&state_dir);
        let artifact = sample_external_analysis_artifact_json("Unsupported");
        fs::write(&artifact_path, artifact.to_string()).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_external_analysis_artifact",
                reason: error.to_string(),
            }
        })?;
        let config = serde_json::json!({ "artifact_paths": [artifact_path.display().to_string()] });
        fs::write(&config_path, config.to_string()).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_external_analysis_config",
                reason: error.to_string(),
            }
        })?;

        let result = run_cli(&string_args(&[
            "external-analysis",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]));

        let _ = fs::remove_file(&artifact_path);
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);
        assert!(matches!(
            result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "external_analysis.provenance.tool_kind",
                ..
            })
        ));
        Ok(())
    }

    fn sample_external_analysis_artifact_json(tool_kind: &str) -> serde_json::Value {
        let source = serde_json::json!({
            "artifact_id": "vericoder-trajectory",
            "path": "artifacts/vericoder-trajectory.json",
            "digest": "sha256:0123456789abcdef",
            "schema_version": "vericoder.trajectory.v1"
        });
        serde_json::json!({
            "schema_version": "changebot.external-analysis.v1",
            "artifact_id": "external-analysis-1",
            "provenance": {
                "tool_kind": tool_kind,
                "tool_version": "0.1.0",
                "invocation_id": "invocation-1",
                "backend_id": "vericoder-mvp",
                "profile_id": "proof-trajectory-import",
                "capabilities": ["ReadOnlyAnalysis", "ProofChecking"]
            },
            "source_artifacts": [source.clone()],
            "observations": [{
                "observation_id": "obs-1",
                "kind": "ProofTrajectory",
                "span": {
                    "repository_id": "local/repository",
                    "file_path": "src/lib.rs",
                    "start_line": 3,
                    "end_line": 5,
                    "selected_text_digest": "sha256:0123456789abcdef"
                },
                "evidence_refs": [source.clone()],
                "confidence_ppm": 900000,
                "reason_code": "proof-accepted",
                "summary": "Vericoder-style proof trajectory accepted for bounded span",
                "bounded_snippet": null
            }],
            "diagnostics": [{
                "severity": "Info",
                "reason_code": "imported",
                "message": "artifact imported",
                "evidence_ref": source.clone()
            }],
            "no_mutation": {
                "status": "Verified",
                "evidence_refs": [source],
                "reason_code": null
            }
        })
    }

    #[test]
    fn extraction_radar_writes_fixed_report_only_artifacts() -> Result<()> {
        let state_dir = std::env::temp_dir().join("changebot-extraction-radar-artifacts");
        let scanner_path = std::env::temp_dir().join("changebot-extraction-scanner.json");
        let config_path = std::env::temp_dir().join("changebot-extraction-radar-config.json");
        let _ = fs::remove_dir_all(&state_dir);
        let scanner_output = serde_json::json!({
            "schema_version": "changebot.extraction-scanner.v1",
            "backend": "fixture-scanner",
            "clusters": [
                {
                    "cluster_id": "shared-helper",
                    "duplicated_lines": 24,
                    "duplicated_tokens": 160,
                    "similarity_ppm": 940000,
                    "regions": [
                        {
                            "repository_id": "repo-a",
                            "file_path": "src/lib.rs",
                            "language": "rust",
                            "start_line": 10,
                            "end_line": 33,
                            "line_count": 24,
                            "token_count": 80,
                            "selected_text_digest": "sha256:a"
                        },
                        {
                            "repository_id": "repo-b",
                            "file_path": "src/util.rs",
                            "language": "rust",
                            "start_line": 4,
                            "end_line": 27,
                            "line_count": 24,
                            "token_count": 80,
                            "selected_text_digest": "sha256:b"
                        }
                    ]
                },
                {
                    "cluster_id": "generated-helper",
                    "duplicated_lines": 30,
                    "duplicated_tokens": 180,
                    "similarity_ppm": 980000,
                    "regions": [
                        {
                            "repository_id": "repo-a",
                            "file_path": "src/generated/bindings.rs",
                            "language": "rust",
                            "start_line": 1,
                            "end_line": 30,
                            "line_count": 30,
                            "token_count": 90,
                            "selected_text_digest": "sha256:c"
                        },
                        {
                            "repository_id": "repo-b",
                            "file_path": "src/generated/bindings.rs",
                            "language": "rust",
                            "start_line": 1,
                            "end_line": 30,
                            "line_count": 30,
                            "token_count": 90,
                            "selected_text_digest": "sha256:d"
                        }
                    ]
                }
            ]
        });
        fs::write(&scanner_path, scanner_output.to_string()).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.scanner_output",
                reason: error.to_string(),
            }
        })?;
        let config = ExtractionRadarConfigFile {
            scanner_output_path: scanner_path.display().to_string(),
            bounds: Some(ExtractionRadarBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "extraction-radar",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let report: ExtractionRadarOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(report.stage_count, 5);
        assert!(report.reasoning_requests_path.is_some());
        assert!(report.reasoning_report_path.is_none());
        assert!(state_dir.join("extraction-radar-input.json").is_file());
        assert!(state_dir.join("extraction-candidates.json").is_file());
        assert!(state_dir.join("extraction-report.json").is_file());
        assert!(state_dir.join("extraction-dashboard.json").is_file());
        assert!(
            state_dir
                .join("extraction-reasoning-requests.json")
                .is_file()
        );

        let dashboard_path = state_dir.join("extraction-dashboard.json");
        let dashboard: ExtractionRadarDashboard = read_json_file(&dashboard_path)?;
        assert_eq!(dashboard.candidate_count, 1);
        assert_eq!(dashboard.high_confidence_extraction_count, 1);
        assert_eq!(dashboard.repo_spread, 2);
        assert_eq!(dashboard.source_artifact_paths.len(), 3);
        let generated_count = dashboard
            .excluded_cluster_counts
            .iter()
            .find(|count| count.reason == ExtractionExclusionReason::Generated)
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "test.dashboard.exclusions",
                reason: "missing generated exclusion count".to_owned(),
            })?;
        assert_eq!(generated_count.count, 1);
        Ok(())
    }

    #[test]
    fn extraction_radar_hermes_dry_run_writes_reasoning_report() -> Result<()> {
        let state_dir = std::env::temp_dir().join("changebot-extraction-radar-hermes-state");
        let scanner_path =
            std::env::temp_dir().join("changebot-extraction-radar-hermes-scanner.json");
        let config_path =
            std::env::temp_dir().join("changebot-extraction-radar-hermes-config.json");
        let _ = fs::remove_dir_all(&state_dir);
        let scanner_output = serde_json::json!({
            "schema_version": "changebot.extraction-scanner.v1",
            "backend": "fixture-scanner",
            "clusters": [{
                "cluster_id": "shared-helper",
                "duplicated_lines": 24,
                "duplicated_tokens": 160,
                "similarity_ppm": 940000,
                "regions": [
                    {"repository_id":"repo-a","file_path":"src/lib.rs","language":"rust","start_line":10,"end_line":33,"line_count":24,"token_count":80,"selected_text_digest":"sha256:a"},
                    {"repository_id":"repo-b","file_path":"src/util.rs","language":"rust","start_line":4,"end_line":27,"line_count":24,"token_count":80,"selected_text_digest":"sha256:b"}
                ]
            }]
        });
        fs::write(&scanner_path, scanner_output.to_string()).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.scanner_output",
                reason: error.to_string(),
            }
        })?;
        let config = ExtractionRadarConfigFile {
            scanner_output_path: scanner_path.display().to_string(),
            bounds: Some(ExtractionRadarBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "extraction-radar",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--hermes-dry-run",
            "--binary",
            "definitely-not-invoked-hermes",
        ]))?;
        let report: ExtractionRadarOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(report.stage_count, 6);
        assert!(report.reasoning_report_path.is_some());
        let requests = fs::read_to_string(state_dir.join("extraction-reasoning-requests.json"))
            .map_err(|error| changebot_core::Error::InvalidPolicy {
                field: "test.requests",
                reason: error.to_string(),
            })?;
        let reasoning = fs::read_to_string(state_dir.join("extraction-reasoning-report.json"))
            .map_err(|error| changebot_core::Error::InvalidPolicy {
                field: "test.reasoning",
                reason: error.to_string(),
            })?;
        assert!(requests.contains("ClassifyExtractionCandidate"));
        assert!(requests.contains("shared-helper"));
        assert!(reasoning.contains("\"mode\": \"dry-run\""));
        assert!(reasoning.contains("was not invoked"));
        Ok(())
    }

    #[test]
    fn tigerstyle_radar_writes_fixed_report_only_artifacts() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-tigerstyle-radar-root");
        let state_dir = std::env::temp_dir().join("changebot-tigerstyle-radar-state");
        let config_path = std::env::temp_dir().join("changebot-tigerstyle-radar-config.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(root.join("src")).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.root",
                reason: error.to_string(),
            }
        })?;
        let source_path = root.join("src/lib.rs");
        fs::write(&source_path, "pub fn value() -> u32 { 1 }\n").map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let fixture_path = root.join("tigerstyle.ndjson");
        fs::write(&fixture_path, tigerstyle_fixture_ndjson()).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.fixture",
                reason: error.to_string(),
            }
        })?;
        let before = fs::read_to_string(&source_path).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let config = TigerstyleRadarConfigFile {
            repository_root: root.display().to_string(),
            fixture_path: Some(fixture_path.display().to_string()),
            command_args: Some(vec![
                "cargo".to_owned(),
                "tigerstyle".to_owned(),
                "check".to_owned(),
                "--output-format".to_owned(),
                "json".to_owned(),
            ]),
            tool_version: Some("fixture-0.1".to_owned()),
            policy: Some(TigerstyleThresholdPolicy::smoke()),
            bounds: Some(TigerstyleRadarBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "tigerstyle-radar",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let after = fs::read_to_string(&source_path).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let report: TigerstyleRadarOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;

        assert_eq!(before, after);
        assert_eq!(report.command, "tigerstyle-radar");
        assert_eq!(report.mode, "report-only");
        assert_eq!(report.stage_count, 5);
        assert!(report.reasoning_requests_path.is_some());
        assert!(report.reasoning_report_path.is_none());
        assert!(state_dir.join("tigerstyle-radar-input.json").is_file());
        assert!(state_dir.join("tigerstyle-findings.json").is_file());
        assert!(state_dir.join("tigerstyle-report.json").is_file());
        assert!(state_dir.join("tigerstyle-dashboard.json").is_file());
        assert!(
            state_dir
                .join("tigerstyle-reasoning-requests.json")
                .is_file()
        );
        assert!(!state_dir.join("tigerstyle-reasoning-report.json").exists());
        assert!(!root.join("tigerstyle-report.json").exists());

        let findings: TigerstyleFindingsArtifact =
            read_json_file(&state_dir.join("tigerstyle-findings.json"))?;
        let dashboard: TigerstyleRadarDashboard =
            read_json_file(&state_dir.join("tigerstyle-dashboard.json"))?;
        assert_eq!(findings.finding_count, 2);
        assert_eq!(dashboard.finding_count, 2);
        assert_eq!(dashboard.error_count, 1);
        assert_eq!(dashboard.warning_count, 1);
        assert_eq!(dashboard.source_artifact_paths.len(), 3);
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    #[test]
    fn radar_demo_writes_end_to_end_fixture_directory() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-radar-demo-fixture");
        let _ = fs::remove_dir_all(&root);

        let output = run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let report: RadarDemoReport = serde_json::from_str(&output).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.radar_demo_report",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.command, "radar-demo");
        assert_eq!(report.mode, "write");
        assert_eq!(report.external_source, "normalized");
        assert_eq!(report.config_paths.len(), 5);
        assert!(report.run_reports.is_empty());
        assert!(root.join("README.md").exists());
        assert!(root.join("fixtures/repo-a/src/lib.rs").exists());

        let extraction_config = root.join("configs/extraction-radar.json");
        let tigerstyle_config = root.join("configs/tigerstyle-radar.json");
        let external_config = root.join("configs/external-analysis.json");
        let radar_config = root.join("configs/radar-correlate.json");
        let extraction_state = root.join("state/extraction");
        let tigerstyle_state = root.join("state/tigerstyle");
        let external_state = root.join("state/external");
        let radar_state = root.join("state/radar");

        let _ = run_cli(&string_args(&[
            "extraction-radar",
            "--config",
            &extraction_config.display().to_string(),
            "--state-dir",
            &extraction_state.display().to_string(),
            "--hermes-dry-run",
        ]))?;
        let _ = run_cli(&string_args(&[
            "tigerstyle-radar",
            "--config",
            &tigerstyle_config.display().to_string(),
            "--state-dir",
            &tigerstyle_state.display().to_string(),
            "--hermes-dry-run",
        ]))?;
        let _ = run_cli(&string_args(&[
            "external-analysis",
            "--config",
            &external_config.display().to_string(),
            "--state-dir",
            &external_state.display().to_string(),
        ]))?;
        let _ = run_cli(&string_args(&[
            "radar-correlate",
            "--config",
            &radar_config.display().to_string(),
            "--state-dir",
            &radar_state.display().to_string(),
            "--hermes-dry-run",
        ]))?;

        let correlation: serde_json::Value =
            read_json_file(&radar_state.join("radar-correlation-report.json"))?;
        let dashboard =
            correlation
                .get("dashboard")
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.radar_demo_dashboard",
                    reason: "missing dashboard".to_owned(),
                })?;
        assert_eq!(
            dashboard
                .get("overlap_count")
                .and_then(serde_json::Value::as_u64),
            Some(2)
        );
        assert_eq!(
            correlation
                .get("external_correlations")
                .and_then(serde_json::Value::as_array)
                .map(Vec::len),
            Some(1)
        );
        Ok(())
    }

    #[test]
    fn radar_demo_run_executes_end_to_end_pipeline() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-radar-demo-run-fixture");
        let _ = fs::remove_dir_all(&root);
        let output = run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
            "--run",
        ]))?;
        let report: RadarDemoReport = serde_json::from_str(&output).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.radar_demo_run_report",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.mode, "run");
        assert_eq!(report.run_reports.len(), 4);
        assert!(
            root.join("state/extraction/extraction-report.json")
                .is_file()
        );
        assert!(
            root.join("state/tigerstyle/tigerstyle-report.json")
                .is_file()
        );
        assert!(
            root.join("state/external/external-analysis-report.json")
                .is_file()
        );

        let correlation: serde_json::Value =
            read_json_file(&root.join("state/radar/radar-correlation-report.json"))?;
        let dashboard =
            correlation
                .get("dashboard")
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.radar_demo_run_dashboard",
                    reason: "missing dashboard".to_owned(),
                })?;
        assert_eq!(
            dashboard
                .get("overlap_count")
                .and_then(serde_json::Value::as_u64),
            Some(2)
        );
        assert_eq!(
            correlation
                .get("external_correlations")
                .and_then(serde_json::Value::as_array)
                .map(Vec::len),
            Some(1)
        );
        Ok(())
    }

    #[test]
    fn radar_demo_vericoder_wrapper_run_executes_wrapper_handoff() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-radar-demo-vericoder-run-fixture");
        let _ = fs::remove_dir_all(&root);
        let output = run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
            "--external-source",
            "vericoder-wrapper",
            "--run",
        ]))?;
        let report: RadarDemoReport = serde_json::from_str(&output).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.radar_demo_vericoder_run_report",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.mode, "run");
        assert_eq!(report.external_source, "vericoder-wrapper");
        assert_eq!(report.run_reports.len(), 5);
        assert!(
            report
                .run_reports
                .iter()
                .any(|entry| entry.command == "external-analysis wrap-vericoder")
        );
        assert!(
            root.join("fixtures/vericoder-trajectory-record.json")
                .is_file()
        );
        assert!(
            root.join("fixtures/external-analysis-artifact.json")
                .is_file()
        );
        assert!(
            root.join("state/external/vericoder-wrap-report.json")
                .is_file()
        );

        let wrapper_report: serde_json::Value =
            read_json_file(&root.join("state/external/vericoder-wrap-report.json"))?;
        assert_eq!(
            wrapper_report
                .get("status")
                .and_then(serde_json::Value::as_str),
            Some("ok")
        );
        let wrapped_artifact: serde_json::Value =
            read_json_file(&root.join("fixtures/external-analysis-artifact.json"))?;
        assert_eq!(
            wrapped_artifact
                .get("provenance")
                .and_then(|value| value.get("tool_kind"))
                .and_then(serde_json::Value::as_str),
            Some("VericoderMvp")
        );

        let correlation: serde_json::Value =
            read_json_file(&root.join("state/radar/radar-correlation-report.json"))?;
        assert_eq!(
            correlation
                .get("external_correlations")
                .and_then(serde_json::Value::as_array)
                .map(Vec::len),
            Some(1)
        );
        let reasons = correlation
            .get("external_correlations")
            .and_then(serde_json::Value::as_array)
            .and_then(|items| items.first())
            .and_then(|item| item.get("match_reasons"))
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "test.radar_demo_vericoder_match_reasons",
                reason: "missing external correlation reasons".to_owned(),
            })?;
        assert!(reasons.iter().any(|reason| reason == "SpanOverlap"));
        assert!(reasons.iter().any(|reason| reason == "SelectedTextDigest"));

        let dashboard: serde_json::Value =
            read_json_file(&root.join("state/radar/radar-correlation-dashboard.json"))?;
        assert_eq!(
            dashboard
                .get("external_observation_count")
                .and_then(serde_json::Value::as_u64),
            Some(1)
        );
        assert_eq!(
            dashboard
                .get("external_correlation_count")
                .and_then(serde_json::Value::as_u64),
            Some(1)
        );
        assert_eq!(
            dashboard
                .get("external_correlated_candidate_count")
                .and_then(serde_json::Value::as_u64),
            Some(1)
        );
        let external_tool_counts = dashboard
            .get("external_counts_by_tool_kind")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "test.radar_demo_external_tool_counts",
                reason: "missing external tool counts".to_owned(),
            })?;
        assert!(external_tool_counts.iter().any(|entry| {
            entry.get("key").and_then(serde_json::Value::as_str) == Some("VericoderMvp")
                && entry.get("count").and_then(serde_json::Value::as_u64) == Some(1)
        }));
        Ok(())
    }

    #[test]
    fn config_lint_accepts_demo_radar_pipeline_configs() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-config-lint-demo-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
            "--run",
        ]))?;

        for (kind, path) in [
            (
                "extraction-radar",
                root.join("configs/extraction-radar.json"),
            ),
            (
                "tigerstyle-radar",
                root.join("configs/tigerstyle-radar.json"),
            ),
            (
                "external-analysis",
                root.join("configs/external-analysis.json"),
            ),
            ("radar-correlate", root.join("configs/radar-correlate.json")),
        ] {
            let output = run_cli(&string_args(&[
                "config",
                "lint",
                "--kind",
                kind,
                "--input",
                &path.display().to_string(),
            ]))?;
            let report: ConfigLintReport = serde_json::from_str(&output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.config_lint_report",
                    reason: error.to_string(),
                }
            })?;
            assert_eq!(report.command, "config lint");
            assert_eq!(report.kind, kind);
            assert_eq!(report.status, "ok");
            assert_eq!(report.diagnostic_count, 0);
            assert!(report.diagnostics.is_empty());
        }
        Ok(())
    }

    #[test]
    fn pipeline_lint_accepts_demo_manifest() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-pipeline-lint-demo-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
            "--run",
        ]))?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        let report_path = root.join("configs/pipeline-lint-report.json");

        let output = run_cli(&string_args(&[
            "pipeline",
            "lint",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
        ]))?;
        let stdout_report: PipelineLintReport = serde_json::from_str(&output).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_lint_report",
                reason: error.to_string(),
            }
        })?;
        let file_report: PipelineLintReport = read_json_file(&report_path)?;
        assert_eq!(stdout_report, file_report);
        assert_eq!(stdout_report.command, "pipeline lint");
        assert_eq!(stdout_report.status, "ok");
        assert_eq!(stdout_report.stage_count, 4);
        assert_eq!(stdout_report.diagnostic_count, 0);
        assert!(stdout_report.diagnostics.is_empty());
        assert!(
            stdout_report
                .stages
                .iter()
                .all(|stage| stage.status == "ok")
        );
        Ok(())
    }

    #[test]
    fn pipeline_lint_rejects_manifest_order_export_mismatch() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-pipeline-lint-mismatch-manifest");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("configs")).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_lint_manifest_dir",
                reason: error.to_string(),
            }
        })?;
        let manifest_path = root.join("configs/pipeline-manifest.json");
        write_json_file(
            &manifest_path,
            &serde_json::json!({
                "schema_version": "changebot.nickel-pipeline.v1",
                "state_dir": root.join("state"),
                "config_exports": [
                    { "kind": "extraction-radar", "field": "configs.extraction_radar", "path": root.join("configs/extraction-radar.json") }
                ],
                "lint_order": ["extraction-radar", "radar-correlate"]
            }),
        )?;
        let report_path = root.join("configs/pipeline-lint-report.json");
        let lint_result = run_cli(&string_args(&[
            "pipeline",
            "lint",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
        ]));
        let Err(error) = lint_result else {
            return invalid_policy(
                "test.pipeline_lint_manifest_mismatch",
                "manifest mismatch unexpectedly passed pipeline lint",
            );
        };
        assert!(error.to_string().contains("missing pipeline export"));
        let report: PipelineLintReport = read_json_file(&report_path)?;
        assert_eq!(report.status, "error");
        assert_eq!(report.stage_count, 0);
        assert_eq!(report.diagnostic_count, 1);
        let diagnostic =
            report
                .diagnostics
                .first()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_lint_manifest_diagnostic",
                    reason: "expected manifest diagnostic".to_owned(),
                })?;
        assert_eq!(diagnostic.field, "pipeline_lint.lint_order");
        let sarif_path = root.join("configs/pipeline-lint-report.sarif");
        let sarif_output = run_cli(&string_args(&[
            "pipeline",
            "sarif",
            "--input",
            &report_path.display().to_string(),
            "--output",
            &sarif_path.display().to_string(),
        ]))?;
        let sarif: serde_json::Value = serde_json::from_str(&sarif_output).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_lint_sarif",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(sarif.get("version"), Some(&serde_json::json!("2.1.0")));
        assert_eq!(
            sarif.pointer("/runs/0/properties/diagnosticCount"),
            Some(&serde_json::json!(1))
        );
        assert_eq!(
            sarif.pointer("/runs/0/results/0/ruleId"),
            Some(&serde_json::json!("validation_error"))
        );
        assert!(sarif_path.exists());
        Ok(())
    }

    #[test]
    fn pipeline_lint_rejects_unsupported_manifest_schema() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-pipeline-lint-unsupported-schema");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("configs")).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_lint_schema_dir",
                reason: error.to_string(),
            }
        })?;
        let manifest_path = root.join("configs/pipeline-manifest.json");
        write_json_file(
            &manifest_path,
            &serde_json::json!({
                "schema_version": "changebot.nickel-pipeline.v0",
                "config_exports": [],
                "lint_order": []
            }),
        )?;
        let report_path = root.join("configs/pipeline-lint-report.json");
        let lint_result = run_cli(&string_args(&[
            "pipeline",
            "lint",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
        ]));
        let Err(error) = lint_result else {
            return invalid_policy(
                "test.pipeline_lint_unsupported_schema",
                "unsupported schema unexpectedly passed pipeline lint",
            );
        };
        assert!(
            error
                .to_string()
                .contains("unsupported pipeline manifest schema")
        );
        let report: PipelineLintReport = read_json_file(&report_path)?;
        assert_eq!(report.status, "error");
        assert_eq!(report.stage_count, 0);
        assert_eq!(report.diagnostic_count, 1);
        let diagnostic =
            report
                .diagnostics
                .first()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_lint_schema_diagnostic",
                    reason: "expected schema diagnostic".to_owned(),
                })?;
        assert_eq!(diagnostic.field, "pipeline_lint.schema_version");
        Ok(())
    }

    #[test]
    fn pipeline_lint_preserves_stage_diagnostics() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-pipeline-lint-stage-diagnostic");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
            "--run",
        ]))?;
        let radar_config_path = root.join("configs/radar-correlate.json");
        let mut config: RadarCorrelateConfigFile = read_json_file(&radar_config_path)?;
        config.extraction_candidates_path = root
            .join("state/tigerstyle/tigerstyle-findings.json")
            .display()
            .to_string();
        write_json_file(&radar_config_path, &config)?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        let report_path = root.join("configs/pipeline-lint-stage-diagnostic.json");

        let lint_result = run_cli(&string_args(&[
            "pipeline",
            "lint",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
        ]));
        let Err(error) = lint_result else {
            return invalid_policy(
                "test.pipeline_lint_stage_diagnostic",
                "stage diagnostic unexpectedly passed pipeline lint",
            );
        };
        assert!(error.to_string().contains("artifact kind mismatch"));
        let report: PipelineLintReport = read_json_file(&report_path)?;
        assert_eq!(report.status, "error");
        assert_eq!(report.stage_count, 4);
        assert_eq!(report.diagnostic_count, 1);
        let diagnostic =
            report
                .diagnostics
                .first()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_lint_stage_diagnostic_report",
                    reason: "expected stage diagnostic".to_owned(),
                })?;
        assert_eq!(diagnostic.code, "artifact_kind_mismatch");
        assert_eq!(
            diagnostic.field,
            "radar_correlation.extraction_candidates_path"
        );
        assert_eq!(
            diagnostic.artifact_role.as_deref(),
            Some("extraction_candidates")
        );
        Ok(())
    }

    #[test]
    fn pipeline_run_executes_demo_manifest_in_order() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-pipeline-run-demo-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        let report_path = root.join("configs/pipeline-run-report.json");
        let junit_path = root.join("configs/pipeline-run-report.xml");

        let output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
            "--junit-output",
            &junit_path.display().to_string(),
        ]))?;
        let stdout_report: PipelineRunReport = serde_json::from_str(&output).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_run_report",
                reason: error.to_string(),
            }
        })?;
        let file_report: PipelineRunReport = read_json_file(&report_path)?;
        assert_eq!(stdout_report, file_report);
        assert_eq!(stdout_report.command, "pipeline run");
        assert_eq!(stdout_report.status, "ok");
        assert_eq!(stdout_report.stage_count, 4);
        assert_eq!(stdout_report.skipped_stage_count, 0);
        assert_eq!(stdout_report.diagnostic_count, 0);
        assert_eq!(
            stdout_report
                .lint_report
                .as_ref()
                .map(|report| report.status.as_str()),
            Some("ok")
        );
        assert!(
            stdout_report
                .stages
                .iter()
                .all(|stage| stage.status == "ok")
        );
        assert!(
            root.join("state/extraction/extraction-report.json")
                .is_file()
        );
        assert!(
            root.join("state/tigerstyle/tigerstyle-report.json")
                .is_file()
        );
        assert!(
            root.join("state/external/external-analysis-report.json")
                .is_file()
        );
        assert!(
            root.join("state/radar/radar-correlation-report.json")
                .is_file()
        );
        let junit = fs::read_to_string(&junit_path).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_run_junit_read",
                reason: error.to_string(),
            }
        })?;
        assert!(junit.contains("<testsuite name=\"changebot.pipeline.run\" tests=\"4\" failures=\"0\" skipped=\"0\" errors=\"0\">"));
        assert!(
            junit.contains("<testcase classname=\"changebot.pipeline\" name=\"extraction-radar\"")
        );
        assert!(junit.contains("<property name=\"manifest_path\""));

        let text_summary = run_cli(&string_args(&[
            "pipeline",
            "summarize",
            "--input",
            &report_path.display().to_string(),
        ]))?;
        assert!(
            text_summary
                .contains("pipeline run: status=ok stages=4 skipped=0 failed=0 diagnostics=0")
        );
        assert!(text_summary.contains("stage extraction-radar: status=ok"));
        let json_summary_output = run_cli(&string_args(&[
            "pipeline",
            "summarize",
            "--input",
            &report_path.display().to_string(),
            "--format",
            "json",
        ]))?;
        let json_summary: PipelineRunSummary =
            serde_json::from_str(&json_summary_output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_summary_json",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(json_summary.command, "pipeline summarize");
        assert_eq!(json_summary.source_status, "ok");
        assert_eq!(json_summary.stage_count, 4);
        assert_eq!(json_summary.failed_stage_count, 0);
        Ok(())
    }

    #[test]
    fn pipeline_run_resume_skips_existing_stage_reports() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-pipeline-run-resume-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        let first_report_path = root.join("configs/pipeline-run-first.json");
        let resume_report_path = root.join("configs/pipeline-run-resume.json");
        let resume_junit_path = root.join("configs/pipeline-run-resume.xml");

        let first_output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &first_report_path.display().to_string(),
        ]))?;
        let first_report: PipelineRunReport =
            serde_json::from_str(&first_output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_first_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(first_report.status, "ok");
        assert_eq!(first_report.skipped_stage_count, 0);

        let resume_output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &resume_report_path.display().to_string(),
            "--junit-output",
            &resume_junit_path.display().to_string(),
            "--resume",
        ]))?;
        let resume_report: PipelineRunReport =
            serde_json::from_str(&resume_output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(resume_report.status, "ok");
        assert_eq!(resume_report.stage_count, 4);
        assert_eq!(resume_report.skipped_stage_count, 4);
        assert!(
            resume_report
                .stages
                .iter()
                .all(|stage| stage.status == "skipped")
        );
        assert!(
            resume_report
                .stages
                .iter()
                .all(|stage| stage.report_path.is_some())
        );
        let resume_junit = fs::read_to_string(&resume_junit_path).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_run_resume_junit_read",
                reason: error.to_string(),
            }
        })?;
        assert!(resume_junit.contains("tests=\"4\" failures=\"0\" skipped=\"4\""));
        assert_eq!(resume_junit.matches("<skipped message=").count(), 4);
        let resume_summary = run_cli(&string_args(&[
            "pipeline",
            "summarize",
            "--input",
            &resume_report_path.display().to_string(),
        ]))?;
        assert!(
            resume_summary
                .contains("pipeline run: status=ok stages=4 skipped=4 failed=0 diagnostics=0")
        );
        assert_eq!(resume_summary.matches("status=skipped").count(), 4);

        let plain_output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &root
                .join("configs/pipeline-run-no-resume.json")
                .display()
                .to_string(),
        ]))?;
        let plain_report: PipelineRunReport =
            serde_json::from_str(&plain_output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_no_resume_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(plain_report.status, "ok");
        assert_eq!(plain_report.skipped_stage_count, 0);
        Ok(())
    }

    #[test]
    fn pipeline_run_resume_reexecutes_invalid_stage_report() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-pipeline-run-resume-invalid-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
        ]))?;

        fs::write(
            root.join("state/extraction/extraction-report.json"),
            "{\"command\":\"wrong-stage\"}\n",
        )
        .map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test.pipeline_run_resume_invalid_report_write",
            reason: error.to_string(),
        })?;

        let resume_output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--resume",
        ]))?;
        let resume_report: PipelineRunReport =
            serde_json::from_str(&resume_output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_invalid_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(resume_report.status, "ok");
        assert_eq!(resume_report.stage_count, 4);
        assert_eq!(resume_report.skipped_stage_count, 2);
        let first_stage =
            resume_report
                .stages
                .first()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_invalid_first_stage",
                    reason: "expected first stage".to_owned(),
                })?;
        assert_eq!(first_stage.kind, "extraction-radar");
        assert_eq!(first_stage.status, "ok");
        let radar_stage =
            resume_report
                .stages
                .last()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_invalid_radar_stage",
                    reason: "expected radar stage".to_owned(),
                })?;
        assert_eq!(radar_stage.kind, "radar-correlate");
        assert_eq!(radar_stage.status, "ok");
        assert!(
            resume_report
                .stages
                .iter()
                .skip(1)
                .take(2)
                .all(|stage| stage.status == "skipped")
        );
        Ok(())
    }

    #[test]
    fn pipeline_run_resume_reexecutes_stale_stage_report() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-pipeline-run-resume-stale-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
        ]))?;

        let extraction_config_path = root.join("configs/extraction-radar.json");
        let config: ExtractionRadarConfigFile = read_json_file(&extraction_config_path)?;
        std::thread::sleep(std::time::Duration::from_secs(1));
        write_json_file(&extraction_config_path, &config)?;

        let resume_output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--resume",
        ]))?;
        let resume_report: PipelineRunReport =
            serde_json::from_str(&resume_output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(resume_report.status, "ok");
        assert_eq!(resume_report.skipped_stage_count, 2);
        let first_stage =
            resume_report
                .stages
                .first()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_first_stage",
                    reason: "expected first stage".to_owned(),
                })?;
        assert_eq!(first_stage.status, "ok");
        let last_stage =
            resume_report
                .stages
                .last()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_last_stage",
                    reason: "expected last stage".to_owned(),
                })?;
        assert_eq!(last_stage.kind, "radar-correlate");
        assert_eq!(last_stage.status, "ok");
        Ok(())
    }

    #[test]
    fn pipeline_run_resume_reexecutes_when_stage_input_artifact_is_newer() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-pipeline-run-resume-stale-input-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
        ]))?;

        let scanner_artifact_path = root.join("fixtures/extraction-scanner.json");
        let scanner_artifact = fs::read_to_string(&scanner_artifact_path).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_run_resume_stale_input_read",
                reason: error.to_string(),
            }
        })?;
        std::thread::sleep(std::time::Duration::from_secs(1));
        fs::write(&scanner_artifact_path, scanner_artifact).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_run_resume_stale_input_write",
                reason: error.to_string(),
            }
        })?;

        let resume_output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--resume",
        ]))?;
        let resume_report: PipelineRunReport =
            serde_json::from_str(&resume_output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_input_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(resume_report.status, "ok");
        assert_eq!(resume_report.skipped_stage_count, 2);
        let extraction_stage =
            resume_report
                .stages
                .first()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_input_extraction_stage",
                    reason: "expected extraction stage".to_owned(),
                })?;
        let tigerstyle_stage =
            resume_report
                .stages
                .get(1)
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_input_tigerstyle_stage",
                    reason: "expected tigerstyle stage".to_owned(),
                })?;
        let external_stage =
            resume_report
                .stages
                .get(2)
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_input_external_stage",
                    reason: "expected external stage".to_owned(),
                })?;
        let radar_stage =
            resume_report
                .stages
                .get(3)
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_input_radar_stage",
                    reason: "expected radar stage".to_owned(),
                })?;
        assert_eq!(extraction_stage.kind, "extraction-radar");
        assert_eq!(extraction_stage.status, "ok");
        assert_eq!(radar_stage.kind, "radar-correlate");
        assert_eq!(radar_stage.status, "ok");
        assert_eq!(tigerstyle_stage.status, "skipped");
        assert_eq!(external_stage.status, "skipped");
        Ok(())
    }

    #[test]
    fn pipeline_run_lint_failure_prevents_stage_execution() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-pipeline-run-lint-failure");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        fs::remove_file(root.join("fixtures/extraction-scanner.json")).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_run_remove_fixture",
                reason: error.to_string(),
            }
        })?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        let report_path = root.join("configs/pipeline-run-lint-failure.json");
        let junit_path = root.join("configs/pipeline-run-lint-failure.xml");

        let run_result = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
            "--junit-output",
            &junit_path.display().to_string(),
        ]));
        let Err(error) = run_result else {
            return invalid_policy(
                "test.pipeline_run_lint_failure",
                "pipeline run unexpectedly succeeded after lint failure",
            );
        };
        assert!(error.to_string().contains("extraction"));
        let report: PipelineRunReport = read_json_file(&report_path)?;
        assert_eq!(report.status, "error");
        assert_eq!(report.stage_count, 1);
        let first_stage =
            report
                .stages
                .first()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_lint_failure_stage",
                    reason: "expected lint failure stage".to_owned(),
                })?;
        assert_eq!(first_stage.status, "lint-error");
        let junit = fs::read_to_string(&junit_path).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_run_lint_failure_junit_read",
                reason: error.to_string(),
            }
        })?;
        assert!(junit.contains("tests=\"1\" failures=\"1\" skipped=\"0\""));
        assert!(junit.contains("<failure message=\"lint-error\""));
        let summary_path = root.join("configs/pipeline-run-lint-failure-summary.txt");
        let summarize_result = run_cli(&string_args(&[
            "pipeline",
            "summarize",
            "--input",
            &report_path.display().to_string(),
            "--output",
            &summary_path.display().to_string(),
        ]));
        let Err(summary_error) = summarize_result else {
            return invalid_policy(
                "test.pipeline_run_failure_summary_status",
                "summarize unexpectedly succeeded for failed run",
            );
        };
        assert!(summary_error.to_string().contains("status=error"));
        let summary_text = fs::read_to_string(&summary_path).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_run_failure_summary_read",
                reason: error.to_string(),
            }
        })?;
        assert!(summary_text.contains("pipeline run: status=error stages=1 skipped=0 failed=1"));
        assert!(summary_text.contains("stage extraction-radar: status=lint-error"));
        let sarif_output = run_cli(&string_args(&[
            "pipeline",
            "sarif",
            "--input",
            &report_path.display().to_string(),
        ]))?;
        let sarif: serde_json::Value = serde_json::from_str(&sarif_output).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_run_sarif",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(
            sarif.pointer("/runs/0/properties/sourceStatus"),
            Some(&serde_json::json!("error"))
        );
        assert_eq!(
            sarif.pointer("/runs/0/results/0/properties/sourceCommand"),
            Some(&serde_json::json!("pipeline run"))
        );
        assert!(
            !root
                .join("state/extraction/extraction-report.json")
                .exists()
        );
        Ok(())
    }

    fn write_pipeline_lint_test_manifest(root: &Path) -> Result<PathBuf> {
        let manifest_path = root.join("configs/pipeline-manifest.json");
        write_json_file(
            &manifest_path,
            &serde_json::json!({
                "schema_version": "changebot.nickel-pipeline.v1",
                "state_dir": root.join("state"),
                "config_exports": [
                    { "kind": "extraction-radar", "field": "configs.extraction_radar", "path": root.join("configs/extraction-radar.json") },
                    { "kind": "tigerstyle-radar", "field": "configs.tigerstyle_radar", "path": root.join("configs/tigerstyle-radar.json") },
                    { "kind": "external-analysis", "field": "configs.external_analysis", "path": root.join("configs/external-analysis.json") },
                    { "kind": "radar-correlate", "field": "configs.radar_correlate", "path": root.join("configs/radar-correlate.json") }
                ],
                "lint_order": ["extraction-radar", "tigerstyle-radar", "external-analysis", "radar-correlate"]
            }),
        )?;
        Ok(manifest_path)
    }

    #[test]
    fn config_lint_rejects_stale_tigerstyle_policy_fields() -> Result<()> {
        let config_path = std::env::temp_dir().join("changebot-config-lint-stale-tigerstyle.json");
        fs::write(
            &config_path,
            serde_json::json!({
                "repository_root": "/tmp/changebot-demo",
                "policy": {
                    "profile": "BoundaryFirst",
                    "fail_on_error_count": 1,
                    "fail_on_warning_count": 3
                }
            })
            .to_string(),
        )
        .map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test.config_lint_stale_config",
            reason: error.to_string(),
        })?;

        let lint_result = run_cli(&string_args(&[
            "config",
            "lint",
            "--kind",
            "tigerstyle-radar",
            "--input",
            &config_path.display().to_string(),
        ]));
        let Err(error) = lint_result else {
            return invalid_policy(
                "test.config_lint_stale_policy",
                "stale Tiger Style policy fields unexpectedly passed lint",
            );
        };
        let message = error.to_string();
        assert!(message.contains("stale Tiger Style policy field"));
        assert!(message.contains("max_error_findings"));
        Ok(())
    }

    #[test]
    fn config_lint_rejects_radar_artifact_kind_mismatch() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-config-lint-mismatch-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
            "--run",
        ]))?;

        let radar_config_path = root.join("configs/radar-correlate.json");
        let mut config: RadarCorrelateConfigFile = read_json_file(&radar_config_path)?;
        config.extraction_candidates_path = root
            .join("state/tigerstyle/tigerstyle-findings.json")
            .display()
            .to_string();
        write_json_file(&radar_config_path, &config)?;

        let report_path = root.join("config-lint-mismatch-report.json");
        let lint_result = run_cli(&string_args(&[
            "config",
            "lint",
            "--kind",
            "radar-correlate",
            "--input",
            &radar_config_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
        ]));
        let Err(error) = lint_result else {
            return invalid_policy(
                "test.config_lint_artifact_kind_mismatch",
                "mismatched radar artifact unexpectedly passed lint",
            );
        };
        let message = error.to_string();
        assert!(message.contains("artifact kind mismatch"));
        assert!(message.contains("changebot.extraction-candidates.v1"));
        let report: ConfigLintReport = read_json_file(&report_path)?;
        assert_eq!(report.status, "error");
        assert_eq!(report.diagnostic_count, 1);
        let diagnostic =
            report
                .diagnostics
                .first()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.config_lint_diagnostic",
                    reason: "expected structured diagnostic".to_owned(),
                })?;
        assert_eq!(diagnostic.code, "artifact_kind_mismatch");
        assert_eq!(
            diagnostic.field,
            "radar_correlation.extraction_candidates_path"
        );
        assert_eq!(
            diagnostic.artifact_role.as_deref(),
            Some("extraction_candidates")
        );
        let expected_path = root
            .join("state/tigerstyle/tigerstyle-findings.json")
            .display()
            .to_string();
        assert_eq!(diagnostic.path.as_deref(), Some(expected_path.as_str()));
        assert!(diagnostic.message.contains("artifact kind mismatch"));
        let sarif_output = run_cli(&string_args(&[
            "pipeline",
            "sarif",
            "--input",
            &report_path.display().to_string(),
        ]))?;
        let sarif: serde_json::Value = serde_json::from_str(&sarif_output).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.config_lint_sarif",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(
            sarif.pointer("/runs/0/results/0/ruleId"),
            Some(&serde_json::json!("artifact_kind_mismatch"))
        );
        assert_eq!(
            sarif.pointer("/runs/0/results/0/level"),
            Some(&serde_json::json!("error"))
        );
        assert_eq!(
            sarif.pointer("/runs/0/results/0/properties/sourceCommand"),
            Some(&serde_json::json!("config lint"))
        );
        Ok(())
    }

    #[test]
    fn pipeline_sample_alias_writes_demo_fixture() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-pipeline-sample-fixture");
        let _ = fs::remove_dir_all(&root);
        let output = run_cli(&string_args(&[
            "pipeline",
            "sample",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let report: RadarDemoReport = serde_json::from_str(&output).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.pipeline_sample_report",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.command, "radar-demo");
        assert!(root.join("configs/radar-correlate.json").exists());
        Ok(())
    }

    #[test]
    fn tigerstyle_radar_sample_stdout_emits_valid_config() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-tigerstyle-sample-root");
        let fixture_path = root.join("tigerstyle.ndjson");
        let output = run_cli(&string_args(&[
            "tigerstyle-radar",
            "sample",
            "--repository-root",
            &root.display().to_string(),
            "--fixture-path",
            &fixture_path.display().to_string(),
            "--profile",
            "boundary-first",
            "--max-error-findings",
            "1",
            "--max-warning-findings",
            "3",
            "--fail-on-tool-failure",
        ]))?;
        let config: TigerstyleRadarConfigFile = serde_json::from_str(&output).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.tigerstyle_sample_stdout",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(config.repository_root, root.display().to_string());
        assert_eq!(
            config.fixture_path,
            Some(fixture_path.display().to_string())
        );
        assert_eq!(
            config.policy,
            Some(TigerstyleThresholdPolicy {
                profile: TigerstyleRolloutProfile::BoundaryFirst,
                max_error_findings: 1,
                max_warning_findings: 3,
                fail_on_tool_failure: true,
            })
        );
        assert_eq!(
            config.command_args,
            Some(vec![
                "cargo".to_owned(),
                "tigerstyle".to_owned(),
                "check".to_owned(),
                "--output-format".to_owned(),
                "json".to_owned(),
            ])
        );
        Ok(())
    }

    #[test]
    fn tigerstyle_radar_sample_output_file_round_trips_into_tigerstyle_radar() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-tigerstyle-sample-roundtrip-root");
        let state_dir = std::env::temp_dir().join("changebot-tigerstyle-sample-roundtrip-state");
        let config_path = std::env::temp_dir().join("changebot-tigerstyle-sample-config.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        fs::create_dir_all(root.join("src")).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.root",
                reason: error.to_string(),
            }
        })?;
        fs::write(root.join("src/lib.rs"), "pub fn value() -> u32 { 1 }\n").map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let fixture_path = root.join("tigerstyle.ndjson");
        fs::write(&fixture_path, tigerstyle_fixture_ndjson()).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.fixture",
                reason: error.to_string(),
            }
        })?;

        let sample_output = run_cli(&string_args(&[
            "tigerstyle-radar",
            "sample",
            "--repository-root",
            &root.display().to_string(),
            "--fixture-path",
            &fixture_path.display().to_string(),
            "--profile",
            "BoundaryFirst",
            "--max-error-findings",
            "1",
            "--max-warning-findings",
            "3",
            "--output",
            &config_path.display().to_string(),
        ]))?;
        let sample_report: TigerstyleRadarSampleReport = serde_json::from_str(&sample_output)
            .map_err(|error| changebot_core::Error::InvalidPolicy {
                field: "test.tigerstyle_sample_report",
                reason: error.to_string(),
            })?;
        assert_eq!(sample_report.command, "tigerstyle-radar sample");
        assert_eq!(
            sample_report.output_path,
            Some(config_path.display().to_string())
        );
        assert!(config_path.is_file());

        let radar_output = run_cli(&string_args(&[
            "tigerstyle-radar",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let radar_report: TigerstyleRadarOrchestrationReport = serde_json::from_str(&radar_output)
            .map_err(|error| changebot_core::Error::InvalidPolicy {
                field: "test.tigerstyle_radar_output",
                reason: error.to_string(),
            })?;
        assert_eq!(radar_report.command, "tigerstyle-radar");
        assert!(state_dir.join("tigerstyle-findings.json").is_file());

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    #[test]
    fn tigerstyle_radar_dry_run_writes_reasoning_report() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-cli-tigerstyle-reasoning-root");
        let state_dir = std::env::temp_dir().join("changebot-cli-tigerstyle-reasoning-state");
        let config_path =
            std::env::temp_dir().join("changebot-cli-tigerstyle-reasoning-config.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        fs::create_dir_all(root.join("src")).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.root",
                reason: error.to_string(),
            }
        })?;
        fs::write(root.join("src/lib.rs"), "pub fn value() -> u32 { 1 }\n").map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let fixture_path = root.join("tigerstyle.ndjson");
        fs::write(&fixture_path, tigerstyle_fixture_ndjson()).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.fixture",
                reason: error.to_string(),
            }
        })?;
        let config = TigerstyleRadarConfigFile {
            repository_root: root.display().to_string(),
            fixture_path: Some(fixture_path.display().to_string()),
            command_args: None,
            tool_version: None,
            policy: Some(TigerstyleThresholdPolicy::smoke()),
            bounds: Some(TigerstyleRadarBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "tigerstyle-radar",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--hermes-dry-run",
        ]))?;
        let report: TigerstyleRadarOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;

        assert_eq!(report.mode, "reasoning-dry-run");
        assert_eq!(report.stage_count, 6);
        assert!(
            state_dir
                .join("tigerstyle-reasoning-requests.json")
                .is_file()
        );
        assert!(state_dir.join("tigerstyle-reasoning-report.json").is_file());
        let requests: ReasoningRequestsArtifact =
            read_json_file(&state_dir.join("tigerstyle-reasoning-requests.json"))?;
        let reasoning_report: ReasoningStageReport =
            read_json_file(&state_dir.join("tigerstyle-reasoning-report.json"))?;
        assert_eq!(requests.request_count, 2);
        assert_eq!(reasoning_report.request_count, 2);
        assert!(requests.requests.iter().all(|request| {
            request.request.purpose == changebot_core::HermesPurpose::ClassifyTigerstyleFinding
        }));
        assert!(
            reasoning_report
                .reports
                .iter()
                .all(|report| report.status.contains("was not invoked"))
        );
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    #[test]
    fn radar_correlate_writes_fixed_artifacts_and_preserves_inputs() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-radar-correlate-root");
        let state_dir = std::env::temp_dir().join("changebot-radar-correlate-state");
        let config_path = std::env::temp_dir().join("changebot-radar-correlate-config.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        fs::create_dir_all(root.join("repo-a/src")).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.root",
                reason: error.to_string(),
            }
        })?;
        let source_path = root.join("repo-a/src/lib.rs");
        fs::write(&source_path, "pub fn value() -> u32 { 1 }\n").map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        fs::write(&extraction_path, to_json(&radar_extraction_artifact())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.extraction_artifact",
                reason: error.to_string(),
            }
        })?;
        fs::write(&tiger_path, to_json(&radar_tigerstyle_artifact())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.tigerstyle_artifact",
                reason: error.to_string(),
            }
        })?;
        let before_source = fs::read_to_string(&source_path).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let before_extraction = fs::read_to_string(&extraction_path).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.extraction_artifact",
                reason: error.to_string(),
            }
        })?;
        let before_tiger = fs::read_to_string(&tiger_path).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.tigerstyle_artifact",
                reason: error.to_string(),
            }
        })?;
        let config = RadarCorrelateConfigFile {
            extraction_candidates_path: extraction_path.display().to_string(),
            tigerstyle_findings: vec![RadarCorrelateTigerstyleSourceConfig {
                repository_id: "repo-a".to_owned(),
                path: tiger_path.display().to_string(),
            }],
            external_analysis: Vec::new(),
            external_analysis_bounds: None,
            policy: None,
            bounds: Some(RadarCorrelationBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
            max_artifact_bytes: Some(1024 * 1024),
            max_dashboard_candidate_ids: Some(8),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "radar-correlate",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let report: RadarCorrelationOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;

        assert_eq!(report.command, "radar-correlate");
        assert_eq!(report.mode, "report-only");
        assert_eq!(report.stage_count, 5);
        assert!(state_dir.join("radar-correlation-input.json").is_file());
        assert!(state_dir.join("radar-correlation-overlaps.json").is_file());
        assert!(state_dir.join("radar-correlation-report.json").is_file());
        assert!(state_dir.join("radar-correlation-dashboard.json").is_file());
        assert!(
            state_dir
                .join("radar-correlation-reasoning-requests.json")
                .is_file()
        );
        assert!(
            !state_dir
                .join("radar-correlation-reasoning-report.json")
                .exists()
        );
        assert_eq!(
            before_source,
            fs::read_to_string(&source_path).unwrap_or_default()
        );
        assert_eq!(
            before_extraction,
            fs::read_to_string(&extraction_path).unwrap_or_default()
        );
        assert_eq!(
            before_tiger,
            fs::read_to_string(&tiger_path).unwrap_or_default()
        );
        let overlaps: RadarCorrelationOverlapsArtifact =
            read_json_file(&state_dir.join("radar-correlation-overlaps.json"))?;
        let dashboard: changebot_core::RadarCorrelationDashboard =
            read_json_file(&state_dir.join("radar-correlation-dashboard.json"))?;
        assert_eq!(overlaps.overlap_count, 1);
        assert_eq!(dashboard.overlap_count, 1);
        assert_eq!(dashboard.top_candidate_ids, vec!["cluster-a".to_owned()]);
        assert!(!root.join("radar-correlation-report.json").exists());
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    #[test]
    fn radar_correlate_sample_stdout_emits_valid_config() -> Result<()> {
        let output = run_cli(&string_args(&[
            "radar-correlate",
            "sample",
            "--extraction-candidates",
            "/tmp/extraction-candidates.json",
            "--tigerstyle-findings",
            "/tmp/tigerstyle-findings.json",
            "--tigerstyle-repository-id",
            "repo-a",
            "--external-analysis",
            "/tmp/external-analysis-report.json",
        ]))?;
        let config: RadarCorrelateConfigFile = serde_json::from_str(&output).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.output",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(
            config.extraction_candidates_path,
            "/tmp/extraction-candidates.json"
        );
        assert_eq!(config.tigerstyle_findings.len(), 1);
        assert_eq!(config.external_analysis.len(), 1);
        assert_eq!(config.max_dashboard_candidate_ids, Some(8));
        let artifacts_config = radar_correlation_artifacts_config(config)?;
        artifacts_config.bounds.validate()?;
        artifacts_config.external_analysis_bounds.validate()?;
        Ok(())
    }

    #[test]
    fn radar_correlate_sample_output_config_is_accepted() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-radar-correlate-sample-root");
        let state_dir = std::env::temp_dir().join("changebot-radar-correlate-sample-state");
        let config_path = std::env::temp_dir().join("changebot-radar-correlate-sample.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        fs::create_dir_all(&root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test.root",
            reason: error.to_string(),
        })?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        fs::write(&extraction_path, to_json(&radar_extraction_artifact())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.extraction_artifact",
                reason: error.to_string(),
            }
        })?;
        fs::write(&tiger_path, to_json(&radar_tigerstyle_artifact())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.tigerstyle_artifact",
                reason: error.to_string(),
            }
        })?;

        let sample_output = run_cli(&string_args(&[
            "radar-correlate",
            "sample",
            "--extraction-candidates",
            &extraction_path.display().to_string(),
            "--tigerstyle-findings",
            &tiger_path.display().to_string(),
            "--tigerstyle-repository-id",
            "repo-a",
            "--output",
            &config_path.display().to_string(),
        ]))?;
        let sample_report: RadarCorrelateSampleReport = serde_json::from_str(&sample_output)
            .map_err(|error| changebot_core::Error::InvalidPolicy {
                field: "test.sample_output",
                reason: error.to_string(),
            })?;
        assert_eq!(sample_report.command, "radar-correlate sample");
        assert!(config_path.is_file());

        let output = run_cli(&string_args(&[
            "radar-correlate",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let report: RadarCorrelationOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(report.command, "radar-correlate");
        assert_eq!(report.mode, "report-only");
        assert!(state_dir.join("radar-correlation-report.json").is_file());
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    #[test]
    fn radar_correlate_writes_reasoning_dry_run_artifacts() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-radar-correlate-reasoning-root");
        let state_dir = std::env::temp_dir().join("changebot-radar-correlate-reasoning-state");
        let config_path = std::env::temp_dir().join("changebot-radar-correlate-reasoning.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        fs::create_dir_all(&root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test.root",
            reason: error.to_string(),
        })?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        fs::write(&extraction_path, to_json(&radar_extraction_artifact())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.extraction_artifact",
                reason: error.to_string(),
            }
        })?;
        fs::write(&tiger_path, to_json(&radar_tigerstyle_artifact())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.tigerstyle_artifact",
                reason: error.to_string(),
            }
        })?;
        let config = RadarCorrelateConfigFile {
            extraction_candidates_path: extraction_path.display().to_string(),
            tigerstyle_findings: vec![RadarCorrelateTigerstyleSourceConfig {
                repository_id: "repo-a".to_owned(),
                path: tiger_path.display().to_string(),
            }],
            external_analysis: Vec::new(),
            external_analysis_bounds: None,
            policy: None,
            bounds: Some(RadarCorrelationBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
            max_artifact_bytes: Some(1024 * 1024),
            max_dashboard_candidate_ids: Some(8),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "radar-correlate",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--hermes-dry-run",
        ]))?;
        let report: RadarCorrelationOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;

        assert_eq!(report.mode, "reasoning-dry-run");
        assert_eq!(report.stage_count, 6);
        let requests: ReasoningRequestsArtifact =
            read_json_file(&state_dir.join("radar-correlation-reasoning-requests.json"))?;
        let reasoning_report: ReasoningStageReport =
            read_json_file(&state_dir.join("radar-correlation-reasoning-report.json"))?;
        assert_eq!(requests.request_count, 1);
        assert_eq!(reasoning_report.request_count, 1);
        assert!(requests.requests.iter().all(|request| {
            request.request.purpose
                == changebot_core::HermesPurpose::ClassifyRadarCorrelationCandidate
        }));
        assert!(reasoning_report.reports.iter().all(|report| {
            report.status.contains("was not invoked") && report.typed_response.is_none()
        }));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    #[test]
    fn radar_correlate_provider_failure_preserves_deterministic_artifacts() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-radar-correlate-failure-root");
        let state_dir = std::env::temp_dir().join("changebot-radar-correlate-failure-state");
        let config_path = std::env::temp_dir().join("changebot-radar-correlate-failure.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        fs::create_dir_all(&root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test.root",
            reason: error.to_string(),
        })?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        fs::write(&extraction_path, to_json(&radar_extraction_artifact())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.extraction_artifact",
                reason: error.to_string(),
            }
        })?;
        fs::write(&tiger_path, to_json(&radar_tigerstyle_artifact())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.tigerstyle_artifact",
                reason: error.to_string(),
            }
        })?;
        let config = RadarCorrelateConfigFile {
            extraction_candidates_path: extraction_path.display().to_string(),
            tigerstyle_findings: vec![RadarCorrelateTigerstyleSourceConfig {
                repository_id: "repo-a".to_owned(),
                path: tiger_path.display().to_string(),
            }],
            external_analysis: Vec::new(),
            external_analysis_bounds: None,
            policy: None,
            bounds: Some(RadarCorrelationBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
            max_artifact_bytes: Some(1024 * 1024),
            max_dashboard_candidate_ids: Some(8),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let result = run_cli(&string_args(&[
            "radar-correlate",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--hermes-execute",
            "--binary",
            "/definitely/missing/changebot-hermes",
        ]));

        assert!(result.is_err());
        assert!(state_dir.join("radar-correlation-report.json").is_file());
        assert!(state_dir.join("radar-correlation-dashboard.json").is_file());
        assert!(
            state_dir
                .join("radar-correlation-reasoning-requests.json")
                .is_file()
        );
        assert!(
            !state_dir
                .join("radar-correlation-reasoning-report.json")
                .exists()
        );
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    fn radar_extraction_artifact() -> serde_json::Value {
        serde_json::json!({
            "schema_version": "changebot.extraction-candidates.v1",
            "command": "extraction-radar",
            "candidate_count": 1,
            "excluded_count": 0,
            "candidates": [radar_candidate()],
            "excluded_candidates": []
        })
    }

    fn radar_tigerstyle_artifact() -> serde_json::Value {
        serde_json::json!({
            "schema_version": "changebot.tigerstyle-findings.v1",
            "command": "tigerstyle-radar",
            "finding_count": 1,
            "findings": [radar_finding()]
        })
    }

    fn radar_candidate() -> ExtractionCandidate {
        ExtractionCandidate {
            cluster_id: "cluster-a".to_owned(),
            regions: vec![changebot_core::ExtractionRegion {
                repository_id: "repo-a".to_owned(),
                file_path: "src/lib.rs".to_owned(),
                language: "rust".to_owned(),
                start_line: 1,
                end_line: 8,
                line_count: 8,
                token_count: 64,
                selected_text_digest: "sha256:radar-a".to_owned(),
            }],
            duplicated_lines: 16,
            duplicated_tokens: 128,
            similarity_ppm: 940_000,
            classification: changebot_core::ExtractionClassification::SharedLibraryCandidate,
            exclusion_reason: None,
            rank_score: 4_000,
        }
    }

    fn radar_finding() -> TigerstyleFinding {
        TigerstyleFinding {
            finding_id: "finding-a".to_owned(),
            lint: "no_unwrap".to_owned(),
            group: changebot_core::TigerstyleGroup::Safety,
            severity: changebot_core::TigerstyleSeverity::Error,
            file_path: "src/lib.rs".to_owned(),
            line: 4,
            column: 1,
            message: "avoid unwrap".to_owned(),
            suggestion: Some("use ?".to_owned()),
            fixability: changebot_core::TigerstyleFixability::MachineApplicable,
            principle: "Handle All Errors".to_owned(),
            crate_name: "changebot".to_owned(),
            rank_score: 1_200,
        }
    }

    fn tigerstyle_fixture_ndjson() -> &'static str {
        r#"{"version":1,"index":"F1","lint":"no_unwrap","group":"tigerstyle::safety","severity":"error","file":"src/lib.rs","line":1,"column":1,"message":"avoid unwrap","suggestion":"use ?","applicability":"MaybeIncorrect","principle":"Handle All Errors","crate_name":"changebot"}
{"version":1,"index":"F2","lint":"compound_assertion","group":"tigerstyle::safety","severity":"warning","file":"src/lib.rs","line":2,"column":1,"message":"split assertion","suggestion":"assert!(a);","applicability":"MachineApplicable","principle":"Assertion Density","crate_name":"changebot"}
"#
    }

    #[test]
    fn operator_stint_dry_run_writes_bounded_artifacts_without_input_leak() -> Result<()> {
        let state_dir = std::env::temp_dir().join("changebot-cli-operator-stint-state");
        let input_path =
            std::env::temp_dir().join("changebot-cli-operator-stint-secret-token-input.json");
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&input_path);
        let stint = sample_operator_stint(DirtyState::Clean, BudgetDecision::Continue);
        fs::write(&input_path, to_json(&stint)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.input",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "operator-stint",
            "--input",
            &input_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--dry-run",
        ]))?;

        assert!(state_dir.join(OPERATOR_STINT_FILE).is_file());
        assert!(state_dir.join(REPO_RESUME_FILE).is_file());
        assert!(state_dir.join(VERIFICATION_RECEIPTS_FILE).is_file());
        assert!(state_dir.join(DELEGATION_RECEIPTS_FILE).is_file());
        assert!(state_dir.join(POST_RUN_REVIEW_FILE).is_file());
        assert!(!output.contains("secret-token-input"));
        let persisted =
            fs::read_to_string(state_dir.join(OPERATOR_STINT_FILE)).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.persisted_stint",
                    reason: error.to_string(),
                }
            })?;
        assert!(!persisted.contains("secret-token-input"));
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&input_path);
        Ok(())
    }

    #[test]
    fn operator_stint_sample_generates_valid_input_and_output_file() -> Result<()> {
        let state_dir = std::env::temp_dir().join("changebot-cli-operator-stint-sample-state");
        let sample_path = std::env::temp_dir().join("changebot-cli-operator-stint-sample.json");
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&sample_path);

        let report_output = run_cli(&string_args(&[
            "operator-stint",
            "sample",
            "--owner",
            "brittonr",
            "--repo-name",
            "changebot",
            "--branch",
            "main",
            "--head-ref",
            "abc123",
            "--objective",
            "dogfood sample generation",
            "--pushed-remote",
            "origin",
            "--pushed-ref",
            "main",
            "--output",
            &sample_path.display().to_string(),
        ]))?;
        let report: OperatorStintSampleReport =
            serde_json::from_str(&report_output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.sample_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(report.command, "operator-stint sample");
        assert_eq!(report.mode, "write");
        assert!(sample_path.is_file());
        assert_eq!(report.sample.repository.repository.owner, "brittonr");
        assert_eq!(report.sample.repository.head_ref.as_deref(), Some("abc123"));
        report
            .sample
            .validate(OperatorBounds::conservative_default())?;

        let stint_output = run_cli(&string_args(&[
            "operator-stint",
            "--input",
            &sample_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--dry-run",
        ]))?;
        let stint_report: OperatorStintArtifactsReport = serde_json::from_str(&stint_output)
            .map_err(|error| changebot_core::Error::InvalidPolicy {
                field: "test.stint_report",
                reason: error.to_string(),
            })?;
        assert_eq!(stint_report.receipt_count, 1);
        assert!(state_dir.join(OPERATOR_STINT_FILE).is_file());
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&sample_path);
        Ok(())
    }

    #[test]
    fn operator_stint_sample_stdout_is_valid_stint_json() -> Result<()> {
        let output = run_cli(&string_args(&[
            "operator-stint",
            "sample",
            "--id",
            "stdout-sample",
            "--forge",
            "plain-git",
        ]))?;
        let stint: OperatorStint = serde_json::from_str(&output).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.sample_stdout",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(stint.id, "stdout-sample");
        assert_eq!(stint.repository.repository.forge, ForgeKind::PlainGit);
        stint.validate(OperatorBounds::conservative_default())
    }

    #[test]
    fn review_schedule_status_reports_operator_summary_and_fail_on_selectors() -> Result<()> {
        let schedule_state_dir =
            std::env::temp_dir().join("changebot-cli-review-schedule-operator-status");
        let operator_state_dir = std::env::temp_dir().join("changebot-cli-operator-status-source");
        let input_path = std::env::temp_dir().join("changebot-cli-operator-status-input.json");
        let _ = fs::remove_dir_all(&schedule_state_dir);
        let _ = fs::remove_dir_all(&operator_state_dir);
        let _ = fs::remove_file(&input_path);
        let config_path = write_temp_json(
            "changebot-cli-review-schedule-operator-status-config.json",
            &sample_schedule_config(),
        )?;
        let dirty_stint = sample_operator_stint(DirtyState::Dirty, BudgetDecision::Continue);
        fs::write(&input_path, to_json(&dirty_stint)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.operator_status_input",
                reason: error.to_string(),
            }
        })?;
        let _ = run_cli(&string_args(&[
            "operator-stint",
            "--input",
            &input_path.display().to_string(),
            "--state-dir",
            &operator_state_dir.display().to_string(),
            "--dry-run",
        ]))?;
        let _ = run_cli(&string_args(&[
            "review-schedule",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &schedule_state_dir.display().to_string(),
            "--dry-run",
            "--observed-at-unix-ms",
            "1",
        ]))?;
        let output = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &schedule_state_dir.display().to_string(),
            "--operator-state-dir",
            &operator_state_dir.display().to_string(),
        ]))?;
        let status: ReviewScheduleStatusReport =
            serde_json::from_str(&output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.status_output",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(status.operator_status.dirty_state, "dirty");
        assert_eq!(status.operator_status.commit_status, "success");
        assert!(status.operator_status.dirty_after_mutation);
        assert_eq!(status.operator_status.active_openspec_queue.len(), 1);
        let fail_on = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &schedule_state_dir.display().to_string(),
            "--operator-state-dir",
            &operator_state_dir.display().to_string(),
            "--fail-on",
            "dirty_after_mutation",
        ]));
        assert!(matches!(
            fail_on,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review_schedule.status.fail_on",
                ..
            })
        ));
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_dir_all(&schedule_state_dir);
        let _ = fs::remove_dir_all(&operator_state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_status_reports_operator_only_without_schedule_state() -> Result<()> {
        let schedule_state_dir =
            std::env::temp_dir().join("changebot-cli-review-schedule-operator-only-status");
        let operator_state_dir = std::env::temp_dir().join("changebot-cli-operator-only-source");
        let input_path = std::env::temp_dir().join("changebot-cli-operator-only-input.json");
        let _ = fs::remove_dir_all(&schedule_state_dir);
        let _ = fs::remove_dir_all(&operator_state_dir);
        let _ = fs::remove_file(&input_path);
        let mut stint = sample_operator_stint(DirtyState::Clean, BudgetDecision::Continue);
        stint.repository.active_openspec_changes.clear();
        fs::write(&input_path, to_json(&stint)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.operator_only_input",
                reason: error.to_string(),
            }
        })?;
        let _ = run_cli(&string_args(&[
            "operator-stint",
            "--input",
            &input_path.display().to_string(),
            "--state-dir",
            &operator_state_dir.display().to_string(),
            "--dry-run",
        ]))?;
        let output = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &schedule_state_dir.display().to_string(),
            "--operator-state-dir",
            &operator_state_dir.display().to_string(),
        ]))?;
        let status: ReviewScheduleStatusReport =
            serde_json::from_str(&output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.operator_only_status_output",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(status.mode, "operator-only");
        assert_eq!(status.health, "ok");
        assert_eq!(status.run_count, 0);
        assert_eq!(status.operator_status.active_openspec_queue.len(), 0);
        assert!(
            status
                .operator_status
                .next_step
                .contains("no active queue exists")
        );
        assert!(
            schedule_state_dir
                .join(REVIEW_SCHEDULE_LAST_STATUS_FILE)
                .is_file()
        );
        let fail_on = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &schedule_state_dir.display().to_string(),
            "--operator-state-dir",
            &operator_state_dir.display().to_string(),
            "--fail-on",
            "missing_receipts",
        ]))?;
        let fail_on_status: ReviewScheduleStatusReport =
            serde_json::from_str(&fail_on).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.operator_only_fail_on_output",
                    reason: error.to_string(),
                }
            })?;
        assert!(!fail_on_status.alerting);
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_dir_all(&schedule_state_dir);
        let _ = fs::remove_dir_all(&operator_state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_status_operator_only_fail_on_missing_receipts() -> Result<()> {
        let schedule_state_dir =
            std::env::temp_dir().join("changebot-cli-review-schedule-operator-only-fail-on");
        let operator_state_dir =
            std::env::temp_dir().join("changebot-cli-operator-only-fail-on-source");
        let input_path =
            std::env::temp_dir().join("changebot-cli-operator-only-fail-on-input.json");
        let _ = fs::remove_dir_all(&schedule_state_dir);
        let _ = fs::remove_dir_all(&operator_state_dir);
        let _ = fs::remove_file(&input_path);
        let mut stint = sample_operator_stint(DirtyState::Clean, BudgetDecision::Continue);
        stint.receipts.clear();
        stint.verified_commit = None;
        fs::write(&input_path, to_json(&stint)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test.operator_only_missing_receipts_input",
                reason: error.to_string(),
            }
        })?;
        let _ = run_cli(&string_args(&[
            "operator-stint",
            "--input",
            &input_path.display().to_string(),
            "--state-dir",
            &operator_state_dir.display().to_string(),
            "--dry-run",
        ]))?;
        let fail_on = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &schedule_state_dir.display().to_string(),
            "--operator-state-dir",
            &operator_state_dir.display().to_string(),
            "--fail-on",
            "missing_receipts",
        ]));
        assert!(matches!(
            fail_on,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review_schedule.status.fail_on",
                ..
            })
        ));
        assert!(
            schedule_state_dir
                .join(REVIEW_SCHEDULE_LAST_STATUS_FILE)
                .is_file()
        );
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_dir_all(&schedule_state_dir);
        let _ = fs::remove_dir_all(&operator_state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_dry_run_writes_planned_items_and_retains_runs() -> Result<()> {
        let state_dir = std::env::temp_dir().join("changebot-cli-review-schedule-state");
        let _ = fs::remove_dir_all(&state_dir);
        let config_path = write_temp_json(
            "changebot-cli-review-schedule-config.json",
            &sample_schedule_config(),
        )?;
        let old_a = state_dir.join("runs/0000-aaa-old");
        let old_b = state_dir.join("runs/9999-old-b");
        fs::create_dir_all(&old_a).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        fs::create_dir_all(&old_b).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;

        let output = run_cli(&string_args(&[
            "review-schedule",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--dry-run",
            "--observed-at-unix-ms",
            "1",
        ]))?;
        let _ = fs::remove_file(&config_path);

        assert!(output.contains("\"command\": \"review-schedule\""));
        assert!(output.contains("\"mode\": \"dry-run\""));
        assert!(output.contains("\"run_count\": 1"));
        assert!(output.contains("\"planned_count\": 1"));
        assert!(output.contains("\"skipped_count\": 1"));
        assert!(state_dir.join("review-schedule-report.json").exists());
        assert!(state_dir.join("review-schedule-rollup.json").exists());
        assert!(state_dir.join("review-schedule-index.json").exists());
        assert!(output.contains("\"rollup_report_path\""));
        assert!(output.contains("\"index_report_path\""));
        let rollup: ReviewScheduleRollupReport =
            read_json_file(&state_dir.join("review-schedule-rollup.json"))?;
        assert_eq!(rollup.command, "review-schedule-rollup");
        assert_eq!(rollup.run_count, 1);
        assert_eq!(rollup.planned_count, 1);
        assert_eq!(rollup.skipped_count, 1);
        assert_eq!(rollup.dashboard_count, 0);
        let index: ReviewScheduleIndexReport =
            read_json_file(&state_dir.join("review-schedule-index.json"))?;
        assert_eq!(index.command, "review-schedule-index");
        assert_eq!(
            index.latest_schedule_report_path,
            state_dir
                .join("review-schedule-report.json")
                .display()
                .to_string()
        );
        assert_eq!(
            index.latest_rollup_report_path,
            state_dir
                .join("review-schedule-rollup.json")
                .display()
                .to_string()
        );
        assert_eq!(index.retained_rollups.len(), 1);
        assert!(
            state_dir
                .join("runs/0000-acme-project-7/review-schedule-item.json")
                .exists()
        );
        assert!(!old_a.exists());
        assert!(old_b.exists());
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_dry_run_validates_discovery_without_token() -> Result<()> {
        let state_dir =
            std::env::temp_dir().join("changebot-cli-review-schedule-discovery-dry-run");
        let _ = fs::remove_dir_all(&state_dir);
        let mut config = sample_schedule_config();
        let repository = config.schedule.repositories.first_mut().ok_or(
            changebot_core::Error::InvalidPolicy {
                field: "test_schedule",
                reason: "missing schedule repository".to_owned(),
            },
        )?;
        repository.discover_open_change_requests = true;
        repository.discovery_base_branch = Some("main".to_owned());
        repository.discovery_limit = 2;

        let config_path = write_temp_json(
            "changebot-cli-review-schedule-discovery-config.json",
            &config,
        )?;
        let output = run_cli(&string_args(&[
            "review-schedule",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--dry-run",
        ]))?;
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);

        assert!(output.contains("\"mode\": \"dry-run\""));
        assert!(output.contains("\"planned_count\": 1"));
        Ok(())
    }

    #[test]
    fn review_schedule_repository_reasoning_override_is_reported_in_dry_run() -> Result<()> {
        let state_dir =
            std::env::temp_dir().join("changebot-cli-review-schedule-reasoning-override");
        let _ = fs::remove_dir_all(&state_dir);
        let mut config = sample_schedule_config();
        let repository = config.schedule.repositories.first_mut().ok_or(
            changebot_core::Error::InvalidPolicy {
                field: "test_schedule",
                reason: "missing schedule repository".to_owned(),
            },
        )?;
        let mut override_policy = default_reasoning_policy();
        override_policy.cli = "clankers".to_owned();
        override_policy.binary = "./clankers".to_owned();
        override_policy.toolsets = Some("none".to_owned());
        repository.reasoning = Some(override_policy);

        let config_path = write_temp_json(
            "changebot-cli-review-schedule-reasoning-override-config.json",
            &config,
        )?;
        let output = run_cli(&string_args(&[
            "review-schedule",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--dry-run",
        ]))?;
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);

        assert!(output.contains("\"reasoning_cli\": \"clankers\""));
        assert!(output.contains("\"planned_count\": 1"));
        Ok(())
    }

    #[test]
    fn config_rejects_invalid_scheduled_repository_reasoning_override() -> Result<()> {
        let mut config = sample_schedule_config();
        let repository = config.schedule.repositories.first_mut().ok_or(
            changebot_core::Error::InvalidPolicy {
                field: "test_schedule",
                reason: "missing schedule repository".to_owned(),
            },
        )?;
        let mut override_policy = default_reasoning_policy();
        override_policy.cli = "ambient-shell".to_owned();
        repository.reasoning = Some(override_policy);

        let result = validate_operator_config(&config);
        assert!(matches!(
            result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "reasoning_cli.cli",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_schedule_lock_rejects_overlap() -> Result<()> {
        let state_dir = std::env::temp_dir().join("changebot-cli-review-schedule-lock");
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        fs::write(state_dir.join("review-schedule.lock"), "existing\n").map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_lock",
                reason: error.to_string(),
            }
        })?;
        let config_path = write_temp_json(
            "changebot-cli-review-schedule-lock-config.json",
            &sample_schedule_config(),
        )?;

        let result = run_cli(&string_args(&[
            "review-schedule",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--dry-run",
        ]));
        assert!(matches!(
            result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review_schedule.lock",
                ..
            })
        ));
        let pre_run_failure_path = state_dir.join(REVIEW_SCHEDULE_PRE_RUN_FAILURE_FILE);
        let pre_run_failure: ReviewSchedulePreRunFailureReport =
            read_json_file(&pre_run_failure_path)?;
        assert_eq!(pre_run_failure.status, "failed");
        assert_eq!(pre_run_failure.health, "alert");
        assert_eq!(
            pre_run_failure.failure_code,
            ReviewScheduleFailureCode::LockContention
        );
        let status_output = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &state_dir.display().to_string(),
            "--format",
            "json",
        ]))?;
        let status: ReviewScheduleStatusReport =
            serde_json::from_str(&status_output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test_status_json",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(status.health, "alert");
        assert!(status.alerting);
        assert_eq!(status.mode, "pre-run-failure");
        assert_eq!(status.failed_count, 1);
        assert_eq!(status.pre_run_failure_count, 1);
        assert_eq!(status.failure_code_counts.len(), 1);
        let pre_run_status_result = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &state_dir.display().to_string(),
            "--format",
            "text",
            "--fail-on",
            "pre_run_failure",
        ]));
        assert!(matches!(
            pre_run_status_result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review_schedule.status.fail_on",
                ..
            })
        ));
        let last_status_path = state_dir.join(REVIEW_SCHEDULE_LAST_STATUS_FILE);
        let last_status: ReviewScheduleLastStatusReport = read_json_file(&last_status_path)?;
        assert_eq!(last_status.health, "alert");
        assert_eq!(last_status.mode, "pre-run-failure");
        assert_eq!(last_status.pre_run_failure_count, 1);
        assert_eq!(last_status.fail_on_selector_count, 1);
        assert_eq!(last_status.matched_selector_count, 1);
        assert!(
            last_status
                .matched_selectors
                .iter()
                .any(|selector| selector == "pre_run_failure")
        );
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn review_dry_run_plans_hermes_and_review_effects() -> Result<()> {
        let path = write_temp_json("changebot-cli-review-input.json", &sample_review_input())?;
        let args = string_args(&[
            "review",
            "--input",
            &path.display().to_string(),
            "--dry-run",
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&path);

        assert!(output.contains("\"command\": \"review\""));
        assert!(output.contains("\"mode\": \"dry-run\""));
        assert!(output.contains("\"command\": \"review\""));
        assert!(output.contains("ReviewDiff"));
        assert!(output.contains("PostReviewComment"));
        assert!(output.contains("SubmitReview"));
        assert!(output.contains("\"publication_report\": null"));
        Ok(())
    }

    #[test]
    fn review_report_exposes_escalation_notes() -> Result<()> {
        let mut input = sample_review_input();
        let file =
            input
                .diff
                .files
                .first_mut()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.diff.files",
                    reason: "missing sample file".to_owned(),
                })?;
        file.inline_anchors.clear();
        let path = write_temp_json("changebot-cli-review-escalations-input.json", &input)?;
        let args = string_args(&[
            "review",
            "--input",
            &path.display().to_string(),
            "--dry-run",
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&path);

        assert!(output.contains("\"escalation_note_count\": 1"));
        assert!(output.contains("\"escalation_reason_code_counts\""));
        assert!(output.contains("\"count\": 1"));
        assert!(output.contains("\"escalation_notes\""));
        assert!(output.contains("requested inline review comment could not be anchored"));
        assert!(output.contains("\"reason_code\": \"unanchored_inline_comment\""));
        assert!(output.contains("\"finding_count\": 1"));
        assert!(output.contains("\"file_path\": \"src/lib.rs\""));
        Ok(())
    }

    #[test]
    fn review_publish_dry_run_validates_neutral_review_effects_without_provider() -> Result<()> {
        let path = write_temp_json(
            "changebot-cli-review-publish-input.json",
            &sample_review_input(),
        )?;
        let args = string_args(&[
            "review",
            "--input",
            &path.display().to_string(),
            "--publish-dry-run",
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&path);

        assert!(output.contains("\"mode\": \"publish-dry-run\""));
        assert!(output.contains("\"posted_comment_count\": 1"));
        assert!(output.contains("\"submitted_review_count\": 1"));
        assert!(output.contains("review-comment-1"));
        assert!(output.contains("\"routing_reason_code_counts\""));
        assert!(output.contains("\"routing_reason_code\": \"inline_posted\""));
        assert!(output.contains("\"count\": 1"));
        assert!(output.contains("\"comment_details\""));
        assert!(output.contains("\"channel\": \"inline\""));
        assert!(output.contains("\"routing_reason_code\": \"inline_posted\""));
        Ok(())
    }

    #[test]
    fn review_publication_report_records_issue_thread_fallback_channel() -> Result<()> {
        let repository = default_repository();
        let comment = ReviewCommentDraft {
            change_request_id: "cr-7".to_owned(),
            file_path: "src/lib.rs".to_owned(),
            line_range: Some(LineRange { start: 3, end: 3 }),
            body: "Fallback comment.".to_owned(),
            severity: ReviewSeverity::Warning,
            inline_anchor: None,
        };
        let effects = vec![Effect::PostReviewComment { comment }];
        let report = publish_review_effects_dry_run(
            &repository,
            ForgeCapabilities::full_review_forge(),
            &effects,
        )?;

        assert_eq!(report.posted_comment_count, 1);
        assert_eq!(report.comment_details.len(), 1);
        let detail =
            report
                .comment_details
                .first()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.comment_details",
                    reason: "expected one comment detail".to_owned(),
                })?;
        assert_eq!(detail.channel, ReviewCommentPublicationChannel::IssueThread);
        let count = report.routing_reason_code_counts.first().ok_or_else(|| {
            changebot_core::Error::InvalidPolicy {
                field: "test.routing_reason_code_counts",
                reason: "expected one routing reason code count".to_owned(),
            }
        })?;
        assert_eq!(
            count.routing_reason_code,
            ReviewCommentRoutingReasonCode::MissingInlineAnchor
        );
        assert_eq!(count.count, 1);
        assert_eq!(
            detail.routing_reason_code,
            ReviewCommentRoutingReasonCode::MissingInlineAnchor
        );
        let ranged_comment = ReviewCommentDraft {
            change_request_id: "cr-7".to_owned(),
            file_path: "src/lib.rs".to_owned(),
            line_range: Some(LineRange { start: 3, end: 5 }),
            body: "Ranged fallback comment.".to_owned(),
            severity: ReviewSeverity::Warning,
            inline_anchor: Some(ReviewInlineAnchor {
                commit_id: "abc123".to_owned(),
                file_path: "src/lib.rs".to_owned(),
                line: 5,
                side: ReviewInlineSide::Right,
                start_line: Some(3),
                start_side: Some(ReviewInlineSide::Right),
            }),
        };
        assert_eq!(
            review_comment_routing_reason_code(
                &ranged_comment,
                ReviewCommentPublicationChannel::IssueThread,
            ),
            ReviewCommentRoutingReasonCode::RangeUnsupported
        );
        Ok(())
    }

    #[test]
    fn review_publish_execute_requires_config_before_provider() -> Result<()> {
        let path = write_temp_json(
            "changebot-cli-review-publish-execute-no-config-input.json",
            &sample_forgejo_review_input(),
        )?;
        let result = run_cli(&string_args(&[
            "review",
            "--input",
            &path.display().to_string(),
            "--publish-execute",
        ]));
        let _ = fs::remove_file(&path);

        assert!(matches!(
            result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review.config",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_publish_execute_rejects_repository_mismatch_before_token() -> Result<()> {
        let input_path = write_temp_json(
            "changebot-cli-review-publish-execute-mismatch-input.json",
            &sample_review_input(),
        )?;
        let config_path = write_temp_json(
            "changebot-cli-review-publish-execute-mismatch-config.json",
            &sample_enabled_publication_config(),
        )?;
        let result = run_cli(&string_args(&[
            "review",
            "--input",
            &input_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--publish-execute",
        ]));
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_file(&config_path);

        assert!(matches!(
            result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review.repository",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_publish_execute_resolves_token_only_after_readiness() -> Result<()> {
        let input_path = write_temp_json(
            "changebot-cli-review-publish-execute-token-input.json",
            &sample_forgejo_review_input(),
        )?;
        let config_path = write_temp_json(
            "changebot-cli-review-publish-execute-token-config.json",
            &sample_enabled_publication_config(),
        )?;
        let result = run_cli(&string_args(&[
            "review",
            "--input",
            &input_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--publish-execute",
        ]));
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_file(&config_path);

        assert!(matches!(
            result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "forgejo.token.env",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_orchestrate_from_input_writes_fixed_artifacts() -> Result<()> {
        let state_dir = std::env::temp_dir().join("changebot-review-orchestrate-artifacts");
        let _ = fs::remove_dir_all(&state_dir);
        let input_path = write_temp_json(
            "changebot-cli-review-orchestrate-input.json",
            &sample_review_input(),
        )?;
        let config_path = write_temp_json(
            "changebot-cli-review-orchestrate-config.json",
            &sample_operator_config(),
        )?;
        let output = run_cli(&string_args(&[
            "review-orchestrate",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--input",
            &input_path.display().to_string(),
            "--publish-dry-run",
        ]))?;
        let report: ReviewOrchestrationReport = serde_json::from_str(&output).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_json",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.command, "review-orchestrate");
        assert_eq!(report.input_source, "input-file");
        assert_eq!(report.stage_count, 6);
        assert!(state_dir.join("review-input.json").exists());
        assert!(state_dir.join("inline-anchor-coverage.json").exists());
        assert!(state_dir.join("review-report.json").exists());
        assert_eq!(
            report.inline_anchor_coverage_path,
            state_dir
                .join("inline-anchor-coverage.json")
                .display()
                .to_string()
        );
        let coverage: InlineAnchorCoverageReport =
            read_json_file(&state_dir.join("inline-anchor-coverage.json"))?;
        assert_eq!(coverage.command, "review-orchestrate");
        assert_eq!(coverage.total_anchor_count, 1);
        assert_eq!(coverage.right_anchor_count, 1);
        assert_eq!(coverage.left_anchor_count, 0);
        assert!(state_dir.join("review-report.json").exists());
        assert!(state_dir.join("review-hermes-requests.json").exists());
        assert!(state_dir.join("review-publish-report.json").exists());
        assert!(state_dir.join("review-dashboard.json").exists());
        assert!(state_dir.join("review-orchestration-report.json").exists());
        let review_report: ReviewRunReport = read_json_file(&state_dir.join("review-report.json"))?;
        assert_eq!(review_report.mode, "orchestrate");
        assert!(review_report.publication_report.is_some());
        let dashboard: ReviewDashboardReport =
            read_json_file(&state_dir.join("review-dashboard.json"))?;
        assert_eq!(dashboard.command, "review-dashboard");
        assert_eq!(dashboard.finding_count, review_report.finding_count);
        assert_eq!(dashboard.total_anchor_count, coverage.total_anchor_count);
        assert_eq!(dashboard.posted_comment_count, 1);
        assert!(dashboard.publish_report_path.is_some());
        assert!(!dashboard.routing_reason_code_counts.is_empty());
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_rollup_aggregates_child_dashboard_counts() -> Result<()> {
        let state_dir = std::env::temp_dir().join("changebot-review-schedule-rollup");
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test.state_dir",
            reason: error.to_string(),
        })?;
        let repository = sample_review_input().repository;
        let dashboard_path = state_dir.join("review-dashboard.json");
        let dashboard = ReviewDashboardReport {
            command: "review-dashboard".to_owned(),
            repository: repository.clone(),
            change_request_id: "7".to_owned(),
            review_report_path: state_dir.join("review-report.json").display().to_string(),
            inline_anchor_coverage_path: state_dir
                .join("inline-anchor-coverage.json")
                .display()
                .to_string(),
            publish_report_path: Some(
                state_dir
                    .join("review-publish-report.json")
                    .display()
                    .to_string(),
            ),
            finding_count: 2,
            effect_count: 3,
            escalation_note_count: 1,
            escalation_reason_code_counts: vec![ReviewEscalationReasonCodeCount {
                reason_code: ReviewEscalationReasonCode::UnanchoredInlineComment,
                count: 1,
            }],
            total_anchor_count: 4,
            left_anchor_count: 1,
            right_anchor_count: 3,
            files_with_anchors: 2,
            posted_comment_count: 1,
            routing_reason_code_counts: vec![ReviewCommentRoutingReasonCodeCount {
                routing_reason_code: ReviewCommentRoutingReasonCode::MissingInlineAnchor,
                count: 1,
            }],
        };
        write_json_file(&dashboard_path, &dashboard)?;
        let runs = vec![ReviewScheduleRunReport {
            provider: ProviderKind::Forgejo,
            repository,
            change_request_id: "7".to_owned(),
            reasoning_cli: "hermes".to_owned(),
            state_dir: state_dir.display().to_string(),
            status: "ok".to_owned(),
            failure_code: None,
            review_report_path: Some(state_dir.join("review-report.json").display().to_string()),
            review_dashboard_path: Some(dashboard_path.display().to_string()),
            error: None,
        }];
        let rollup = review_schedule_rollup_report(
            "execute",
            &state_dir,
            &state_dir.join("review-schedule-report.json"),
            0,
            &runs,
        )?;
        assert_eq!(rollup.dashboard_count, 1);
        assert_eq!(rollup.ok_count, 1);
        assert_eq!(rollup.finding_count, 2);
        assert_eq!(rollup.total_anchor_count, 4);
        assert_eq!(rollup.posted_comment_count, 1);
        let escalation_count = rollup
            .escalation_reason_code_counts
            .first()
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "test.escalation_reason_code_counts",
                reason: "expected escalation reason-code count".to_owned(),
            })?;
        let routing_count = rollup.routing_reason_code_counts.first().ok_or_else(|| {
            changebot_core::Error::InvalidPolicy {
                field: "test.routing_reason_code_counts",
                reason: "expected routing reason-code count".to_owned(),
            }
        })?;
        assert_eq!(escalation_count.count, 1);
        assert_eq!(routing_count.count, 1);
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_index_retains_bounded_latest_rollups() -> Result<()> {
        let state_dir = std::env::temp_dir().join("changebot-review-schedule-index");
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test.state_dir",
            reason: error.to_string(),
        })?;
        let index_path = state_dir.join("review-schedule-index.json");
        let existing = ReviewScheduleIndexReport {
            command: "review-schedule-index".to_owned(),
            state_dir: state_dir.display().to_string(),
            latest_schedule_report_path: "previous-schedule-b.json".to_owned(),
            latest_rollup_report_path: "previous-rollup-b.json".to_owned(),
            retained_rollups: vec![
                ReviewScheduleIndexEntry {
                    schedule_report_path: "previous-schedule-a.json".to_owned(),
                    rollup_report_path: "previous-rollup-a.json".to_owned(),
                },
                ReviewScheduleIndexEntry {
                    schedule_report_path: "previous-schedule-b.json".to_owned(),
                    rollup_report_path: "previous-rollup-b.json".to_owned(),
                },
            ],
        };
        write_json_file(&index_path, &existing)?;
        let latest_schedule_path = state_dir.join("review-schedule-report.json");
        let latest_rollup_path = state_dir.join("review-schedule-rollup.json");
        let index = review_schedule_index_report(
            &state_dir,
            &index_path,
            &latest_schedule_path,
            &latest_rollup_path,
            2,
        )?;
        assert_eq!(index.command, "review-schedule-index");
        assert_eq!(
            index.latest_schedule_report_path,
            latest_schedule_path.display().to_string()
        );
        assert_eq!(
            index.latest_rollup_report_path,
            latest_rollup_path.display().to_string()
        );
        assert_eq!(index.retained_rollups.len(), 2);
        let first =
            index
                .retained_rollups
                .first()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.retained_rollups",
                    reason: "expected first retained rollup".to_owned(),
                })?;
        let latest =
            index
                .retained_rollups
                .last()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.retained_rollups",
                    reason: "expected latest retained rollup".to_owned(),
                })?;
        assert_eq!(first.rollup_report_path, "previous-rollup-b.json");
        assert_eq!(
            latest.rollup_report_path,
            latest_rollup_path.display().to_string()
        );
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_failure_codes_classify_known_families() -> Result<()> {
        let mut runs = Vec::new();
        for error in [
            "invalid policy `review_schedule.lock`: another scheduled review run is already active",
            "invalid policy `operator_config`: config field rejected",
            "invalid policy `github.review_fetch`: HTTP provider status failed",
            "unexpected child failure",
        ] {
            runs.push(ReviewScheduleRunReport {
                provider: ProviderKind::Forgejo,
                repository: sample_review_input().repository,
                change_request_id: "7".to_owned(),
                reasoning_cli: "hermes".to_owned(),
                state_dir: "state".to_owned(),
                status: "failed".to_owned(),
                failure_code: None,
                review_report_path: None,
                review_dashboard_path: None,
                error: Some(error.to_owned()),
            });
        }
        let counts = review_schedule_failure_code_counts(&runs)?;
        for expected in [
            ReviewScheduleFailureCode::LockContention,
            ReviewScheduleFailureCode::ConfigError,
            ReviewScheduleFailureCode::ProviderFailure,
            ReviewScheduleFailureCode::Other,
        ] {
            let count = counts
                .iter()
                .find(|count| count.failure_code == expected)
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test.failure_code_counts",
                    reason: "expected failure-code count".to_owned(),
                })?;
            assert_eq!(count.count, 1);
        }
        assert_eq!(
            review_schedule_child_failure_code(&changebot_core::Error::InvalidPolicy {
                field: "review_orchestrate.input",
                reason: "missing input".to_owned(),
            }),
            ReviewScheduleFailureCode::ChildReviewFailure
        );
        assert_eq!(
            review_schedule_failure_code_from_text(
                "invalid policy `review_schedule.lock`: another scheduled review run is already active",
            ),
            ReviewScheduleFailureCode::LockContention
        );
        Ok(())
    }

    #[test]
    fn review_schedule_summarize_reads_latest_index_rollup() -> Result<()> {
        let state_dir = std::env::temp_dir().join("changebot-review-schedule-summarize");
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test.state_dir",
            reason: error.to_string(),
        })?;
        let schedule_path = state_dir.join("review-schedule-report.json");
        let rollup_path = state_dir.join("review-schedule-rollup.json");
        let index_path = state_dir.join("review-schedule-index.json");
        let rollup = ReviewScheduleRollupReport {
            command: "review-schedule-rollup".to_owned(),
            mode: "execute".to_owned(),
            state_dir: state_dir.display().to_string(),
            schedule_report_path: schedule_path.display().to_string(),
            run_count: 2,
            planned_count: 0,
            ok_count: 1,
            failed_count: 1,
            skipped_count: 0,
            failure_code_counts: vec![ReviewScheduleFailureCodeCount {
                failure_code: ReviewScheduleFailureCode::ChildReviewFailure,
                count: 1,
            }],
            dashboard_count: 1,
            finding_count: 3,
            effect_count: 4,
            escalation_note_count: 1,
            escalation_reason_code_counts: vec![ReviewEscalationReasonCodeCount {
                reason_code: ReviewEscalationReasonCode::UnanchoredInlineComment,
                count: 1,
            }],
            total_anchor_count: 5,
            left_anchor_count: 2,
            right_anchor_count: 3,
            files_with_anchors: 2,
            posted_comment_count: 1,
            routing_reason_code_counts: vec![ReviewCommentRoutingReasonCodeCount {
                routing_reason_code: ReviewCommentRoutingReasonCode::InlinePosted,
                count: 1,
            }],
        };
        let index = ReviewScheduleIndexReport {
            command: "review-schedule-index".to_owned(),
            state_dir: state_dir.display().to_string(),
            latest_schedule_report_path: schedule_path.display().to_string(),
            latest_rollup_report_path: rollup_path.display().to_string(),
            retained_rollups: vec![ReviewScheduleIndexEntry {
                schedule_report_path: schedule_path.display().to_string(),
                rollup_report_path: rollup_path.display().to_string(),
            }],
        };
        write_json_file(&rollup_path, &rollup)?;
        write_json_file(&index_path, &index)?;
        let output = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let summary: ReviewScheduleSummaryReport =
            serde_json::from_str(&output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.summary_json",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(summary.command, "review-schedule summarize");
        assert_eq!(summary.ok_count, 1);
        assert_eq!(summary.failed_count, 1);
        assert_eq!(summary.finding_count, 3);
        let failure_count = summary
            .failure_code_counts
            .iter()
            .find(|count| count.failure_code == ReviewScheduleFailureCode::ChildReviewFailure)
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "test.failure_code_counts",
                reason: "expected child review failure count".to_owned(),
            })?;
        assert_eq!(failure_count.count, 1);
        assert_eq!(summary.total_anchor_count, 5);
        assert_eq!(summary.retained_rollup_count, 1);
        assert!(output.contains("\"routing_reason_code\": \"inline_posted\""));
        let text_output = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--format",
            "text",
        ]))?;
        assert!(text_output.contains("review-schedule execute"));
        assert!(text_output.contains("failed=1"));
        let failed_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--fail-on",
            "failed",
        ]));
        assert!(matches!(
            failed_result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review_schedule.summarize.fail_on",
                ..
            })
        ));
        let child_failure_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--fail-on",
            "provider_failure,child_review_failure",
        ]));
        assert!(matches!(
            child_failure_result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review_schedule.summarize.fail_on",
                ..
            })
        ));
        let provider_only_output = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--fail-on",
            "provider_failure",
        ]))?;
        assert!(provider_only_output.contains("\"failed_count\": 1"));
        let status_output = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let status: ReviewScheduleStatusReport =
            serde_json::from_str(&status_output).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test.status_json",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(status.command, "review-schedule status");
        assert_eq!(status.health, "degraded");
        assert!(!status.alerting);
        assert_eq!(status.failed_count, 1);
        assert_eq!(status.pre_run_failure_count, 0);
        assert_eq!(status.fail_on_selector_count, 0);
        let alert_status_result = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &state_dir.display().to_string(),
            "--fail-on",
            "child_review_failure",
        ]));
        assert!(matches!(
            alert_status_result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review_schedule.status.fail_on",
                ..
            })
        ));
        let last_status_path = state_dir.join(REVIEW_SCHEDULE_LAST_STATUS_FILE);
        let last_status: ReviewScheduleLastStatusReport = read_json_file(&last_status_path)?;
        assert_eq!(last_status.command, "review-schedule last-status");
        assert_eq!(last_status.health, "alert");
        assert!(last_status.alerting);
        assert_eq!(last_status.fail_on_selector_count, 1);
        assert_eq!(last_status.matched_selector_count, 1);
        assert_eq!(last_status.failed_count, 1);
        assert_eq!(last_status.pre_run_failure_count, 0);
        assert!(
            last_status
                .fail_on_selectors
                .iter()
                .any(|selector| selector == "child_review_failure")
        );
        assert!(
            last_status
                .matched_selectors
                .iter()
                .any(|selector| selector == "child_review_failure")
        );
        let text_status_output = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &state_dir.display().to_string(),
            "--format",
            "text",
        ]))?;
        assert!(text_status_output.contains("review-schedule status"));
        assert!(text_status_output.contains("health=degraded"));
        assert!(text_status_output.contains("alerting=false"));
        assert!(text_status_output.contains("pre_run_failures=0"));
        let mut default_fail_on_config = sample_schedule_config();
        default_fail_on_config.schedule.summary_fail_on = vec!["child_review_failure".to_owned()];
        let config_path = write_temp_json(
            "changebot-cli-review-schedule-summary-fail-on-config.json",
            &default_fail_on_config,
        )?;
        let configured_failure_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--config",
            &config_path.display().to_string(),
        ]));
        assert!(matches!(
            configured_failure_result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review_schedule.summarize.fail_on",
                ..
            })
        ));
        let configured_status_result = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &state_dir.display().to_string(),
            "--config",
            &config_path.display().to_string(),
        ]));
        assert!(matches!(
            configured_status_result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review_schedule.status.fail_on",
                ..
            })
        ));
        let configured_override_output = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--fail-on",
            "provider_failure",
        ]))?;
        assert!(configured_override_output.contains("\"failed_count\": 1"));
        default_fail_on_config
            .schedule
            .repositories
            .get_mut(0)
            .ok_or(changebot_core::Error::InvalidPolicy {
                field: "test_config",
                reason: "missing scheduled repository".to_owned(),
            })?
            .summary_fail_on = vec!["child_review_failure".to_owned()];
        default_fail_on_config.schedule.summary_fail_on = Vec::new();
        let repo_config_path = write_temp_json(
            "changebot-cli-review-schedule-repo-summary-fail-on-config.json",
            &default_fail_on_config,
        )?;
        let repo_configured_failure_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--config",
            &repo_config_path.display().to_string(),
        ]));
        assert!(matches!(
            repo_configured_failure_result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review_schedule.summarize.fail_on",
                ..
            })
        ));
        default_fail_on_config
            .schedule
            .repositories
            .get_mut(0)
            .ok_or(changebot_core::Error::InvalidPolicy {
                field: "test_config",
                reason: "missing scheduled repository".to_owned(),
            })?
            .summary_fail_on = vec!["unknown".to_owned()];
        let invalid_config_path = write_temp_json(
            "changebot-cli-review-schedule-invalid-summary-fail-on-config.json",
            &default_fail_on_config,
        )?;
        let invalid_config_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--config",
            &invalid_config_path.display().to_string(),
        ]));
        assert!(matches!(
            invalid_config_result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "schedule.repositories.summary_fail_on",
                ..
            })
        ));
        let invalid_fail_on_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--fail-on",
            "unknown",
        ]));
        assert!(matches!(
            invalid_fail_on_result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review_schedule.summarize.fail_on",
                ..
            })
        ));
        let missing_dir = state_dir.join("missing");
        let missing_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &missing_dir.display().to_string(),
        ]));
        assert!(missing_result.is_err());
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn review_orchestrate_rejects_conflicting_input_sources() -> Result<()> {
        let input_path = write_temp_json(
            "changebot-cli-review-orchestrate-conflict-input.json",
            &sample_review_input(),
        )?;
        let config_path = write_temp_json(
            "changebot-cli-review-orchestrate-conflict-config.json",
            &sample_operator_config(),
        )?;
        let state_dir = std::env::temp_dir().join("changebot-review-orchestrate-conflict");
        let result = run_cli(&string_args(&[
            "review-orchestrate",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--input",
            &input_path.display().to_string(),
            "--change-request",
            "7",
        ]));
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);
        assert!(matches!(
            result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "review_orchestrate.input_source",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_fetch_requires_config() -> Result<()> {
        let result = run_cli(&string_args(&["review-fetch", "--change-request", "7"]));
        assert!(matches!(
            result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "--config",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_fetch_validates_before_provider_request() -> Result<()> {
        let config_path = write_temp_json(
            "changebot-cli-review-fetch-token-config.json",
            &sample_enabled_publication_config(),
        )?;
        let result = run_cli(&string_args(&[
            "review-fetch",
            "--config",
            &config_path.display().to_string(),
            "--change-request",
            "7",
            "--observed-at-unix-ms",
            "42",
        ]));
        let _ = fs::remove_file(&config_path);

        assert!(matches!(
            result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "forgejo.token.env",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_rejects_conflicting_modes() -> Result<()> {
        let path = write_temp_json(
            "changebot-cli-review-mode-input.json",
            &sample_review_input(),
        )?;
        let result = run_cli(&string_args(&[
            "review",
            "--input",
            &path.display().to_string(),
            "--dry-run",
            "--publish-dry-run",
        ]));
        let _ = fs::remove_file(&path);

        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn hermes_dry_run_validates_request_without_invoking_cli() -> Result<()> {
        let path = write_temp_json(
            "changebot-cli-hermes-request.json",
            &sample_reasoning_request(),
        )?;
        let args = string_args(&[
            "hermes",
            "--request",
            &path.display().to_string(),
            "--dry-run",
            "--binary",
            "definitely-not-invoked-hermes",
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&path);

        assert!(output.contains("\"command\": \"hermes\""));
        assert!(output.contains("\"mode\": \"dry-run\""));
        assert!(output.contains("hermes was not invoked"));
        assert!(output.contains("\"typed_response\": null"));
        Ok(())
    }

    #[test]
    fn hermes_dry_run_reports_selected_clankers_profile_without_invoking_cli() -> Result<()> {
        let path = write_temp_json(
            "changebot-cli-clankers-request.json",
            &sample_reasoning_request(),
        )?;
        let args = string_args(&[
            "hermes",
            "--request",
            &path.display().to_string(),
            "--dry-run",
            "--cli",
            "clankers",
            "--binary",
            "./clankers",
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&path);

        assert!(output.contains("\"command\": \"clankers\""));
        assert!(output.contains("clankers was not invoked"));
        assert!(output.contains("\"typed_response\": null"));
        Ok(())
    }

    #[test]
    fn reasoning_cli_config_keeps_config_defaults_without_override_flags() -> Result<()> {
        let mut policy = default_reasoning_policy();
        policy.cli = "clankers".to_owned();
        policy.binary = "./clankers".to_owned();
        policy.model = Some("model-a".to_owned());
        policy.provider = Some("provider-a".to_owned());
        policy.toolsets = Some("search".to_owned());
        policy.timeout_secs = Some(45);
        policy.max_stdout_bytes = Some(4096);
        policy.max_stderr_bytes = Some(2048);
        let args = string_args(&[]);
        let options = parse_options(&args)?;

        let config = reasoning_cli_config_from_options(
            &options,
            RunBounds::conservative_default(),
            Some(&policy),
        )?;

        assert_eq!(config.binary, "./clankers");
        assert_eq!(config.command_template.name, "clankers");
        assert_eq!(config.model.as_deref(), Some("model-a"));
        assert_eq!(config.provider.as_deref(), Some("provider-a"));
        assert_eq!(config.toolsets.as_deref(), Some("search"));
        assert_eq!(config.timeout_secs, 45);
        assert_eq!(config.max_stdout_bytes, 4096);
        assert_eq!(config.max_stderr_bytes, 2048);
        Ok(())
    }

    #[test]
    fn reasoning_cli_config_override_flags_do_not_mutate_policy_defaults() -> Result<()> {
        let mut policy = default_reasoning_policy();
        policy.cli = "clankers".to_owned();
        policy.binary = "./clankers".to_owned();
        policy.model = Some("model-a".to_owned());
        let args = string_args(&[
            "--cli", "hermes", "--binary", "hermes", "--model", "model-b",
        ]);
        let options = parse_options(&args)?;

        let config = reasoning_cli_config_from_options(
            &options,
            RunBounds::conservative_default(),
            Some(&policy),
        )?;

        assert_eq!(config.binary, "hermes");
        assert_eq!(config.command_template.name, "hermes");
        assert_eq!(config.model.as_deref(), Some("model-b"));
        assert_eq!(policy.cli, "clankers");
        assert_eq!(policy.binary, "./clankers");
        assert_eq!(policy.model.as_deref(), Some("model-a"));
        Ok(())
    }

    #[test]
    fn hermes_dry_run_uses_clankers_profile_from_config_without_flags() -> Result<()> {
        let request_path = write_temp_json(
            "changebot-cli-clankers-config-request.json",
            &sample_reasoning_request(),
        )?;
        let mut operator_config = sample_operator_config();
        operator_config.reasoning.cli = "clankers".to_owned();
        operator_config.reasoning.binary = "./clankers".to_owned();
        let config_path = write_temp_json("changebot-cli-clankers-config.json", &operator_config)?;
        let args = string_args(&[
            "hermes",
            "--request",
            &request_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&request_path);
        let _ = fs::remove_file(&config_path);

        assert!(output.contains("\"command\": \"clankers\""));
        assert!(output.contains("clankers was not invoked"));
        Ok(())
    }

    #[test]
    fn reasoning_cli_flags_override_configured_reasoning_profile() -> Result<()> {
        let request_path = write_temp_json(
            "changebot-cli-reasoning-override-request.json",
            &sample_reasoning_request(),
        )?;
        let mut operator_config = sample_operator_config();
        operator_config.reasoning.cli = "clankers".to_owned();
        operator_config.reasoning.binary = "./clankers".to_owned();
        let config_path = write_temp_json(
            "changebot-cli-reasoning-override-config.json",
            &operator_config,
        )?;
        let args = string_args(&[
            "hermes",
            "--request",
            &request_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
            "--cli",
            "hermes",
            "--binary",
            "hermes",
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&request_path);
        let _ = fs::remove_file(&config_path);

        assert!(output.contains("\"command\": \"hermes\""));
        assert!(output.contains("hermes was not invoked"));
        Ok(())
    }

    #[test]
    fn hermes_requires_exactly_one_mode() -> Result<()> {
        let path = write_temp_json(
            "changebot-cli-hermes-mode-request.json",
            &sample_reasoning_request(),
        )?;
        let missing = run_cli(&string_args(&[
            "hermes",
            "--request",
            &path.display().to_string(),
        ]));
        let both = run_cli(&string_args(&[
            "hermes",
            "--request",
            &path.display().to_string(),
            "--dry-run",
            "--execute",
        ]));
        let _ = fs::remove_file(&path);

        assert!(missing.is_err());
        assert!(both.is_err());
        Ok(())
    }

    #[test]
    fn hermes_rejects_oversized_request_context() -> Result<()> {
        let mut request = sample_reasoning_request();
        request.context = "abcdef".to_owned();
        request.max_context_bytes = 5;
        let path = write_temp_json("changebot-cli-hermes-oversized-request.json", &request)?;
        let args = string_args(&[
            "hermes",
            "--request",
            &path.display().to_string(),
            "--dry-run",
        ]);

        let output = run_cli(&args);
        let _ = fs::remove_file(&path);

        assert!(matches!(
            output,
            Err(changebot_core::Error::BoundExceeded {
                field: "hermes_request.context_bytes",
                actual: 6,
                max: 5,
            })
        ));
        Ok(())
    }

    #[test]
    fn scan_discovers_cargo_manifest() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-cli-scan");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\nserde = \"1\"\n",
        )
        .map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let args = string_args(&["scan", "--root", &root.display().to_string()]);
        let output = run_cli(&args)?;
        let _ = fs::remove_dir_all(&root);
        assert!(output.contains("manifest_count"));
        assert!(output.contains("serde"));
        Ok(())
    }

    #[test]
    fn plan_rejects_missing_input() {
        let error = run_cli(&string_args(&["plan"]));
        assert!(error.is_err());
    }

    #[test]
    fn apply_requires_explicit_mode() -> Result<()> {
        let temp_path = std::env::temp_dir().join("changebot-cli-apply-plan.json");
        let input = changebot_core::UpdatePlan {
            repository: default_repository(),
            groups: Vec::new(),
            effects: Vec::new(),
        };
        let json = to_json(&input)?;
        fs::write(&temp_path, json).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let args = string_args(&["apply", "--plan", &temp_path.display().to_string()]);
        let error = run_cli(&args);
        let _ = fs::remove_file(&temp_path);
        assert!(error.is_err());
        Ok(())
    }

    #[test]
    fn apply_rejects_push_remote_without_execute_isolation() -> Result<()> {
        let temp_path = std::env::temp_dir().join("changebot-cli-apply-push-plan.json");
        let input = changebot_core::UpdatePlan {
            repository: default_repository(),
            groups: Vec::new(),
            effects: Vec::new(),
        };
        fs::write(&temp_path, to_json(&input)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "apply",
            "--plan",
            &temp_path.display().to_string(),
            "--dry-run",
            "--push-remote",
            "origin",
        ]);
        let error = run_cli(&args);
        let _ = fs::remove_file(&temp_path);
        assert!(error.is_err());
        Ok(())
    }

    #[test]
    fn orchestrate_dry_run_persists_stage_artifacts() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-cli-orchestrate-root");
        let state_dir = std::env::temp_dir().join("changebot-cli-orchestrate-state");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let plan_input_path = root.join("plan-input.json");
        let config_path = root.join("config.json");
        fs::write(&plan_input_path, to_json(&sample_plan_input_file())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        fs::write(&config_path, to_json(&sample_operator_config())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "orchestrate",
            "--plan-input",
            &plan_input_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--root",
            &root.display().to_string(),
            "--dry-run",
        ]);

        let output = run_cli(&args)?;

        assert!(output.contains("\"command\": \"orchestrate\""));
        assert!(output.contains("\"stage_count\": 2"));
        assert!(state_dir.join("plan.json").exists());
        assert!(state_dir.join("apply-report.json").exists());
        assert!(state_dir.join("orchestration-report.json").exists());
        assert!(!state_dir.join("publish-report.json").exists());
        let persisted_apply =
            fs::read_to_string(state_dir.join("apply-report.json")).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test_file",
                    reason: error.to_string(),
                }
            })?;
        assert!(persisted_apply.contains("\"mode\": \"dry-run\""));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn orchestrate_hermes_dry_run_persists_request_and_report_artifacts() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-cli-orchestrate-hermes-root");
        let state_dir = std::env::temp_dir().join("changebot-cli-orchestrate-hermes-state");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let plan_input_path = root.join("plan-input.json");
        let config_path = root.join("config.json");
        let mut input = sample_plan_input_file();
        input.candidates = vec![sample_major_candidate()];
        fs::write(&plan_input_path, to_json(&input)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        fs::write(&config_path, to_json(&sample_operator_config())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "orchestrate",
            "--plan-input",
            &plan_input_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--root",
            &root.display().to_string(),
            "--dry-run",
            "--hermes-dry-run",
            "--binary",
            "definitely-not-invoked-hermes",
        ]);

        let output = run_cli(&args)?;

        assert!(output.contains("\"stage_count\": 4"));
        assert!(state_dir.join("hermes-requests.json").exists());
        assert!(state_dir.join("hermes-report.json").exists());
        let requests =
            fs::read_to_string(state_dir.join("hermes-requests.json")).map_err(|error| {
                changebot_core::Error::InvalidPolicy {
                    field: "test_file",
                    reason: error.to_string(),
                }
            })?;
        let report = fs::read_to_string(state_dir.join("hermes-report.json")).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        assert!(requests.contains("\"request_count\": 1"));
        assert!(requests.contains("\"AssessUpdateRisk\""));
        assert!(report.contains("\"mode\": \"dry-run\""));
        assert!(report.contains("hermes was not invoked"));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn orchestrate_rejects_conflicting_hermes_stage_modes() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-cli-orchestrate-hermes-mode-root");
        let state_dir = std::env::temp_dir().join("changebot-cli-orchestrate-hermes-mode-state");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let plan_input_path = root.join("plan-input.json");
        let config_path = root.join("config.json");
        fs::write(&plan_input_path, to_json(&sample_plan_input_file())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        fs::write(&config_path, to_json(&sample_operator_config())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "orchestrate",
            "--plan-input",
            &plan_input_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--root",
            &root.display().to_string(),
            "--dry-run",
            "--hermes-dry-run",
            "--hermes-execute",
        ]);

        let output = run_cli(&args);
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        assert!(matches!(
            output,
            Err(changebot_core::Error::InvalidPolicy {
                field: "hermes_stage_mode",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn orchestrate_rejects_publish_stage_without_execute_apply() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-cli-orchestrate-publish-root");
        let state_dir = std::env::temp_dir().join("changebot-cli-orchestrate-publish-state");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let plan_input_path = root.join("plan-input.json");
        let config_path = root.join("config.json");
        fs::write(&plan_input_path, to_json(&sample_plan_input_file())?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        fs::write(&config_path, to_json(&sample_enabled_publication_config())?).map_err(
            |error| changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            },
        )?;
        let args = string_args(&[
            "orchestrate",
            "--plan-input",
            &plan_input_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--root",
            &root.display().to_string(),
            "--dry-run",
            "--publish-dry-run",
        ]);

        let error = run_cli(&args)
            .err()
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "test_orchestrate",
                reason: "expected publish stage without execute apply to fail".to_owned(),
            })?;

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        assert_eq!(
            error,
            changebot_core::Error::InvalidPolicy {
                field: "publish_stage_mode",
                reason:
                    "publish stages require orchestrate --execute so guarded apply evidence exists"
                        .to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn config_validates_exported_operator_policy() -> Result<()> {
        let temp_path = std::env::temp_dir().join("changebot-cli-config.json");
        let json = to_json(&sample_operator_config())?;
        fs::write(&temp_path, json).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let args = string_args(&["config", "--input", &temp_path.display().to_string()]);
        let output = run_cli(&args)?;
        let _ = fs::remove_file(&temp_path);
        assert!(output.contains("min_confidence_to_comment"));
        assert!(output.contains("max_updates_per_change_request"));
        Ok(())
    }

    #[test]
    fn config_rejects_unknown_reasoning_cli_profile() -> Result<()> {
        let mut config = sample_operator_config();
        config.reasoning.cli = "ambient-shell".to_owned();

        let result = validate_operator_config(&config);

        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn config_rejects_unbounded_review_confidence() -> Result<()> {
        let temp_path = std::env::temp_dir().join("changebot-cli-bad-config.json");
        let mut config = sample_operator_config();
        config.review.min_confidence_to_comment = 101;
        let json = to_json(&config)?;
        fs::write(&temp_path, json).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let args = string_args(&["config", "--input", &temp_path.display().to_string()]);
        let error = run_cli(&args);
        let _ = fs::remove_file(&temp_path);
        assert!(error.is_err());
        Ok(())
    }

    #[test]
    fn config_accepts_explicit_forgejo_publication() -> Result<()> {
        let mut config = sample_operator_config();
        config.publication = ProviderPublicationPolicy {
            enabled: true,
            provider: Some(ProviderKind::Forgejo),
            forgejo: Some(ForgejoPublicationConfig {
                api_base_url: "https://forge.example".to_owned(),
                owner: "acme".to_owned(),
                repository: "project".to_owned(),
                base_branch: "main".to_owned(),
                head_branch: "changebot/update".to_owned(),
                token_env: "CHANGEBOT_FORGEJO_TOKEN".to_owned(),
                max_response_bytes: 16384,
            }),
            github: None,
        };

        validate_operator_config(&config)
    }

    #[test]
    fn config_accepts_explicit_github_publication() -> Result<()> {
        let mut config = sample_operator_config();
        config.publication = ProviderPublicationPolicy {
            enabled: true,
            provider: Some(ProviderKind::GitHub),
            forgejo: None,
            github: Some(ForgejoPublicationConfig {
                api_base_url: "https://api.github.com".to_owned(),
                owner: "acme".to_owned(),
                repository: "project".to_owned(),
                base_branch: "main".to_owned(),
                head_branch: "changebot/update".to_owned(),
                token_env: "CHANGEBOT_GITHUB_TOKEN".to_owned(),
                max_response_bytes: 16384,
            }),
        };

        validate_operator_config(&config)
    }

    #[test]
    fn config_rejects_plaintext_http_publication_api_base_url() -> Result<()> {
        let mut config = sample_operator_config();
        config.publication = ProviderPublicationPolicy {
            enabled: true,
            provider: Some(ProviderKind::Forgejo),
            forgejo: Some(ForgejoPublicationConfig {
                api_base_url: "http://forge.example".to_owned(),
                owner: "acme".to_owned(),
                repository: "project".to_owned(),
                base_branch: "main".to_owned(),
                head_branch: "changebot/update".to_owned(),
                token_env: "CHANGEBOT_FORGEJO_TOKEN".to_owned(),
                max_response_bytes: 16384,
            }),
            github: None,
        };

        let error = validate_operator_config(&config).err().ok_or_else(|| {
            changebot_core::Error::InvalidPolicy {
                field: "test_config",
                reason: "expected plaintext provider API URL to fail".to_owned(),
            }
        })?;
        assert_eq!(
            error,
            changebot_core::Error::InvalidPolicy {
                field: "publication.forgejo.api_base_url",
                reason: "API base URL must start with https://".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn config_rejects_plaintext_http_scheduled_provider_api_base_url() -> Result<()> {
        let mut config = sample_schedule_config();
        let repository = config.schedule.repositories.first_mut().ok_or_else(|| {
            changebot_core::Error::InvalidPolicy {
                field: "test_schedule",
                reason: "missing scheduled repository".to_owned(),
            }
        })?;
        let github =
            repository
                .github
                .as_mut()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test_schedule.github",
                    reason: "missing scheduled GitHub config".to_owned(),
                })?;
        github.api_base_url = "http://api.github.example".to_owned();

        let error = validate_operator_config(&config).err().ok_or_else(|| {
            changebot_core::Error::InvalidPolicy {
                field: "test_config",
                reason: "expected plaintext scheduled provider API URL to fail".to_owned(),
            }
        })?;
        assert_eq!(
            error,
            changebot_core::Error::InvalidPolicy {
                field: "publication.github.api_base_url",
                reason: "API base URL must start with https://".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn config_rejects_ambient_publication_defaults() -> Result<()> {
        let mut config = sample_operator_config();
        config.publication = ProviderPublicationPolicy {
            enabled: false,
            provider: Some(ProviderKind::Forgejo),
            forgejo: None,
            github: None,
        };

        let error = validate_operator_config(&config).err().ok_or_else(|| {
            changebot_core::Error::InvalidPolicy {
                field: "test_config",
                reason: "expected disabled publication with provider to fail".to_owned(),
            }
        })?;
        assert_eq!(
            error,
            changebot_core::Error::InvalidPolicy {
                field: "publication",
                reason: "disabled publication must not include provider configuration".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn config_rejects_enabled_publication_without_provider_config() -> Result<()> {
        let mut config = sample_operator_config();
        config.publication = ProviderPublicationPolicy {
            enabled: true,
            provider: Some(ProviderKind::Gitea),
            forgejo: None,
            github: None,
        };

        let error = validate_operator_config(&config).err().ok_or_else(|| {
            changebot_core::Error::InvalidPolicy {
                field: "test_config",
                reason: "expected missing forgejo config to fail".to_owned(),
            }
        })?;
        assert_eq!(
            error,
            changebot_core::Error::InvalidPolicy {
                field: "publication.forgejo",
                reason: "enabled Forgejo/Gitea publication requires explicit configuration"
                    .to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn apply_dry_run_reports_executable_update_commands() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-cli-apply-executable");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let temp_path = root.join("changebot-plan.json");
        let plan = plan_update_run(PlanningInput {
            repository: default_repository(),
            candidates: vec![sample_candidate()],
            policy: default_update_policy(),
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::plain_git(),
            observed_at_unix_ms: 1,
        })?;
        let json = to_json(&plan)?;
        fs::write(&temp_path, json).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let args = string_args(&[
            "apply",
            "--plan",
            &temp_path.display().to_string(),
            "--dry-run",
            "--root",
            &root.display().to_string(),
        ]);
        let output = run_cli(&args)?;
        let _ = fs::remove_dir_all(&root);
        assert!(output.contains("execution_plan"));
        assert!(output.contains("preflight"));
        assert!(output.contains("cargo"));
        assert!(output.contains("--precise"));
        Ok(())
    }

    #[test]
    fn apply_dry_run_reports_isolated_worktree_plan() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-cli-apply-isolated");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let worktree_root = root.with_extension("isolated-worktree");
        let temp_path = root.join("changebot-plan.json");
        let plan = plan_update_run(PlanningInput {
            repository: default_repository(),
            candidates: vec![sample_candidate()],
            policy: default_update_policy(),
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::plain_git(),
            observed_at_unix_ms: 1,
        })?;
        fs::write(&temp_path, to_json(&plan)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "apply",
            "--plan",
            &temp_path.display().to_string(),
            "--dry-run",
            "--root",
            &root.display().to_string(),
            "--isolated-worktree",
            &worktree_root.display().to_string(),
            "--base-ref",
            "HEAD",
        ]);
        let output = run_cli(&args)?;
        let _ = fs::remove_dir_all(&root);
        assert!(output.contains("isolation"));
        assert!(output.contains("setup_commands"));
        assert!(output.contains("worktree"));
        assert!(output.contains(&worktree_root.display().to_string()));
        Ok(())
    }

    #[test]
    fn apply_execute_requires_isolated_worktree() -> Result<()> {
        let temp_path = std::env::temp_dir().join("changebot-cli-apply-execute-direct.json");
        let input = changebot_core::UpdatePlan {
            repository: default_repository(),
            groups: Vec::new(),
            effects: Vec::new(),
        };
        fs::write(&temp_path, to_json(&input)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "apply",
            "--plan",
            &temp_path.display().to_string(),
            "--execute",
        ]);
        let error = run_cli(&args);
        let _ = fs::remove_file(&temp_path);
        assert!(error.is_err());
        Ok(())
    }

    #[test]
    fn apply_execute_runs_empty_isolated_plan_and_cleans_up() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-cli-apply-execute-isolated");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        initialize_git_repository_with_commit(&root)?;
        let worktree_root = root.with_extension("execute-worktree");
        let _ = fs::remove_dir_all(&worktree_root);
        let temp_path = root.join("changebot-plan.json");
        let plan = changebot_core::UpdatePlan {
            repository: default_repository(),
            groups: Vec::new(),
            effects: Vec::new(),
        };
        fs::write(&temp_path, to_json(&plan)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "apply",
            "--plan",
            &temp_path.display().to_string(),
            "--execute",
            "--root",
            &root.display().to_string(),
            "--isolated-worktree",
            &worktree_root.display().to_string(),
            "--base-ref",
            "HEAD",
        ]);

        let output = run_cli(&args)?;

        assert!(output.contains("execution_report"));
        assert!(output.contains("workspace_summary"));
        assert!(output.contains("changed_file_count"));
        assert!(output.contains("\"mode\": \"execute\""));
        assert!(output.contains("\"status\": \"Succeeded\""));
        assert!(!worktree_root.exists());
        fs::remove_dir_all(root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        Ok(())
    }

    #[test]
    fn publish_dry_run_validates_execution_report_without_token() -> Result<()> {
        let report_path = write_temp_json(
            "changebot-cli-publish-report.json",
            &successful_apply_report(),
        )?;
        let config_path = write_temp_json(
            "changebot-cli-publish-config.json",
            &sample_enabled_publication_config(),
        )?;
        let args = string_args(&[
            "publish",
            "--execution-report",
            &report_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
        ]);

        let output = run_cli(&args)?;

        let _ = fs::remove_file(report_path);
        let _ = fs::remove_file(config_path);
        assert!(output.contains("\"command\": \"publish\""));
        assert!(output.contains("\"mode\": \"dry-run\""));
        assert!(output.contains("dry-run://changebot/change-requests/changebot/update"));
        assert!(output.contains("refs/heads/changebot/update"));
        assert!(output.contains("\"status\": \"Published\""));
        Ok(())
    }

    #[test]
    fn publish_dry_run_rejects_missing_pushed_ref_before_token() -> Result<()> {
        let mut report = successful_apply_report();
        let execution_report = report.execution_report.as_mut().ok_or_else(|| {
            changebot_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected execution report".to_owned(),
            }
        })?;
        let commit = execution_report.prepared_commit.as_mut().ok_or_else(|| {
            changebot_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected prepared commit".to_owned(),
            }
        })?;
        commit.pushed_ref = None;
        for draft in &mut execution_report.change_request_drafts {
            draft.pushed_ref = None;
        }
        let report_path = write_temp_json("changebot-cli-publish-unpushed-report.json", &report)?;
        let config_path = write_temp_json(
            "changebot-cli-publish-unpushed-config.json",
            &sample_enabled_publication_config(),
        )?;
        let args = string_args(&[
            "publish",
            "--execution-report",
            &report_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
        ]);

        let error = run_cli(&args)
            .err()
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected missing pushed-ref evidence to fail".to_owned(),
            })?;

        let _ = fs::remove_file(report_path);
        let _ = fs::remove_file(config_path);
        assert_eq!(
            error,
            changebot_core::Error::InvalidPolicy {
                field: "publication.pushed_ref",
                reason: "Forgejo/Gitea publication requires pushed-ref evidence from apply --push-remote"
                    .to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn publish_dry_run_rejects_mismatched_configured_head_branch() -> Result<()> {
        let report_path = write_temp_json(
            "changebot-cli-publish-head-mismatch-report.json",
            &successful_apply_report(),
        )?;
        let mut config = sample_enabled_publication_config();
        config
            .publication
            .forgejo
            .as_mut()
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected forgejo config".to_owned(),
            })?
            .head_branch = "changebot/other".to_owned();
        let config_path =
            write_temp_json("changebot-cli-publish-head-mismatch-config.json", &config)?;
        let args = string_args(&[
            "publish",
            "--execution-report",
            &report_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
        ]);

        let error = run_cli(&args)
            .err()
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected mismatched head branch to fail".to_owned(),
            })?;

        let _ = fs::remove_file(report_path);
        let _ = fs::remove_file(config_path);
        assert_eq!(
            error,
            changebot_core::Error::InvalidPolicy {
                field: "publication.forgejo.head_branch",
                reason: "configured head branch must match prepared pushed branch".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn publish_rejects_disabled_publication() -> Result<()> {
        let report_path = write_temp_json(
            "changebot-cli-publish-disabled-report.json",
            &successful_apply_report(),
        )?;
        let config_path = write_temp_json(
            "changebot-cli-publish-disabled-config.json",
            &sample_operator_config(),
        )?;
        let args = string_args(&[
            "publish",
            "--execution-report",
            &report_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
        ]);

        let error = run_cli(&args)
            .err()
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected disabled publication to fail".to_owned(),
            })?;

        let _ = fs::remove_file(report_path);
        let _ = fs::remove_file(config_path);
        assert_eq!(
            error,
            changebot_core::Error::InvalidPolicy {
                field: "publication.enabled",
                reason: "publication must be enabled explicitly".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn publish_requires_apply_execute_report() -> Result<()> {
        let mut report = successful_apply_report();
        report.execution_report = None;
        let report_path = write_temp_json("changebot-cli-publish-missing-report.json", &report)?;
        let config_path = write_temp_json(
            "changebot-cli-publish-missing-config.json",
            &sample_enabled_publication_config(),
        )?;
        let args = string_args(&[
            "publish",
            "--execution-report",
            &report_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
        ]);

        let error = run_cli(&args)
            .err()
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected missing execution report to fail".to_owned(),
            })?;

        let _ = fs::remove_file(report_path);
        let _ = fs::remove_file(config_path);
        assert_eq!(
            error,
            changebot_core::Error::InvalidPolicy {
                field: "publish.execution_report",
                reason: "publish requires an apply --execute report with execution_report evidence"
                    .to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn report_summarizes_plan() -> Result<()> {
        let temp_path = std::env::temp_dir().join("changebot-cli-report-plan.json");
        let plan = plan_update_run(PlanningInput {
            repository: default_repository(),
            candidates: vec![sample_candidate()],
            policy: default_update_policy(),
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::plain_git(),
            observed_at_unix_ms: 1,
        })?;
        let json = to_json(&plan)?;
        fs::write(&temp_path, json).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let args = string_args(&["report", "--plan", &temp_path.display().to_string()]);
        let output = run_cli(&args)?;
        let _ = fs::remove_file(&temp_path);
        assert!(output.contains("repository=local/repository"));
        assert!(output.contains("groups=1"));
        Ok(())
    }

    #[test]
    fn external_analysis_wrap_vericoder_writes_valid_artifact() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-cli-wrap-vericoder");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let trajectory_path = root.join("record.json");
        let output_path = root.join("wrapped").join("external-analysis.json");
        let report_path = root.join("reports").join("wrap-report.json");
        fs::write(&trajectory_path, vericoder_trajectory_fixture()).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;

        let args = string_args(&[
            "external-analysis",
            "wrap-vericoder",
            "--trajectory",
            &trajectory_path.display().to_string(),
            "--trajectory-digest",
            "sha256:15f514ed226a95d21189b207c431e54e6bccf41de6ee9ee175d056df57903102",
            "--repository-id",
            "repo-a",
            "--selected-text-digest",
            "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "--output",
            &output_path.display().to_string(),
            "--report",
            &report_path.display().to_string(),
        ]);
        let report = run_cli(&args)?;

        assert!(report.contains("external-analysis wrap-vericoder"));
        assert!(report.contains("\"status\": \"ok\""));
        assert!(output_path.exists());
        assert!(report_path.exists());
        let persisted_report: VericoderTrajectoryWrapperReport = read_json_file(&report_path)?;
        assert_eq!(persisted_report.status, "ok");
        assert_eq!(persisted_report.observation_count, 1);
        let artifact: changebot_core::ExternalAnalysisArtifact = read_json_file(&output_path)?;
        artifact.validate(ExternalAnalysisBounds::conservative_default())?;
        assert_eq!(
            artifact.provenance.tool_kind,
            changebot_core::ExternalAnalysisToolKind::VericoderMvp
        );
        assert_eq!(artifact.observations.len(), 1);
        let observation =
            artifact
                .observations
                .first()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test_observation",
                    reason: "missing observation".to_owned(),
                })?;
        assert_eq!(observation.reason_code, "vericoder-proof-verified");
        let span =
            observation
                .span
                .as_ref()
                .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                    field: "test_span",
                    reason: "missing span".to_owned(),
                })?;
        assert_eq!(span.repository_id, "repo-a");
        assert_eq!(
            span.file_path,
            "verified-logic/seeds/bounds-index-placeholder/src/input.rs"
        );
        assert_eq!(span.start_line, 4);
        assert_eq!(span.end_line, 10);
        assert_eq!(
            span.selected_text_digest,
            "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        );
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn external_analysis_wrap_vericoder_rejects_wrong_schema() -> Result<()> {
        let root = std::env::temp_dir().join("changebot-cli-wrap-vericoder-bad-schema");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let trajectory_path = root.join("record.json");
        let output_path = root.join("external-analysis.json");
        let mut value: serde_json::Value = serde_json::from_str(vericoder_trajectory_fixture())
            .map_err(|error| changebot_core::Error::InvalidPolicy {
                field: "test_json",
                reason: error.to_string(),
            })?;
        value
            .as_object_mut()
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "test_json",
                reason: "fixture must be an object".to_owned(),
            })?
            .insert(
                "schema_version".to_owned(),
                serde_json::json!("vericoder.future.v9"),
            );
        fs::write(&trajectory_path, to_json(&value)?).map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;

        let args = string_args(&[
            "external-analysis",
            "wrap-vericoder",
            "--trajectory",
            &trajectory_path.display().to_string(),
            "--trajectory-digest",
            "sha256:15f514ed226a95d21189b207c431e54e6bccf41de6ee9ee175d056df57903102",
            "--repository-id",
            "repo-a",
            "--output",
            &output_path.display().to_string(),
        ]);
        let result = run_cli(&args);
        let _ = fs::remove_dir_all(&root);
        assert!(matches!(
            result,
            Err(changebot_core::Error::InvalidPolicy {
                field: "external_analysis.wrap_vericoder.schema_version",
                ..
            })
        ));
        Ok(())
    }

    fn vericoder_trajectory_fixture() -> &'static str {
        r#"{
  "id": "bounds-index-placeholder-trajectory-001",
  "schema_version": "vericoder.trajectory-record.v1",
  "status": "Accepted",
  "original_candidate": {
    "id": "bounds-index-placeholder",
    "node_kind": "Function",
    "source": {
      "path": "verified-logic/seeds/bounds-index-placeholder/src/input.rs",
      "sha256": "bd4b11119a52da4cac74c9c7babe4d9ec9783e09b27cf9fa1093100f62092929"
    },
    "span": {
      "line_start": 4,
      "line_end": 10
    }
  },
  "oracle_outcome": {
    "exit_status": 0,
    "kind": "Verified",
    "promote_to_trajectory_archive": true,
    "sha256": "c3f90c280fb8bf8534be401bf3cf81e33acd08420a4d06f9df1e80961e613faf",
    "transcript": "verified-logic/seeds/bounds-index-placeholder/transcripts/verus.txt"
  },
  "final_contract": {
    "family": "Bounds"
  },
  "index": {
    "local_record_path": "verified-logic/trajectories/bounds-index-placeholder/record.json",
    "proof_family": "Bounds"
  }
}"#
    }

    fn initialize_git_repository_with_commit(root: &Path) -> Result<()> {
        run_git(root, &["init", "-q"])?;
        fs::write(root.join("README.md"), "fixture\n").map_err(|error| {
            changebot_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        run_git(root, &["add", "README.md"])?;
        run_git(
            root,
            &[
                "-c",
                "user.name=Changebot Test",
                "-c",
                "user.email=changebot@example.invalid",
                "commit",
                "-q",
                "-m",
                "initial fixture",
            ],
        )
    }

    fn run_git(root: &Path, args: &[&str]) -> Result<()> {
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .map_err(|error| changebot_core::Error::InvalidPolicy {
                field: "test_git",
                reason: error.to_string(),
            })?;
        if output.status.success() {
            return Ok(());
        }
        invalid_policy(
            "test_git",
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        )
    }
}
