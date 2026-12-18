# Nickel schema and generators for Remora radar/external-analysis pipeline configs.
# Nickel owns human-authored, mergeable pipeline policy here; Rust config lint
# remains the final authority before any pipeline stage executes.
let Positive =
  std.contract.from_validator (fun value =>
    if std.is_number value && std.number.is_integer value && value > 0 then
      'Ok
    else
      'Error { message = "expected a positive integer" }
  )
in
let NonNegative =
  std.contract.from_validator (fun value =>
    if std.is_number value && std.number.is_integer value && value >= 0 then
      'Ok
    else
      'Error { message = "expected a non-negative integer" }
  )
in
let NonEmptyString =
  std.contract.from_validator (fun value =>
    if std.is_string value && std.string.length value > 0 then
      'Ok
    else
      'Error { message = "expected a non-empty string" }
  )
in
let RelativePath =
  std.contract.from_validator (fun value =>
    if
      std.is_string value
      && std.string.length value > 0
      && !(std.string.is_match "^/" value)
      && !(std.string.is_match "(^|/)\\.\\.(/|$)" value)
    then
      'Ok
    else
      'Error { message = "expected a non-empty workspace-relative path without parent traversal" }
  )
in
let Sha256Digest =
  std.contract.from_validator (fun value =>
    if std.is_string value && std.string.is_match "^sha256:[0-9a-f]{64}$" value then
      'Ok
    else
      'Error { message = "expected sha256:<64 lowercase hex chars>" }
  )
in
let ExternalSourceKind =
  std.contract.any_of [
    (std.contract.from_predicate (fun value => value == "normalized")),
    (std.contract.from_predicate (fun value => value == "vericoder-wrapper")),
  ]
in
let TigerstyleProfile =
  std.contract.any_of [
    (std.contract.from_predicate (fun value => value == "BoundaryFirst")),
  ]
in
let TigerstylePolicy = {
  profile | TigerstyleProfile,
  max_error_findings | NonNegative,
  max_warning_findings | NonNegative,
  fail_on_tool_failure | Bool,
}
in
let PipelineModel = {
  output_dir | RelativePath,
  fixture_dir | RelativePath | default = "fixtures",
  config_dir | RelativePath | default = "configs",
  state_dir | RelativePath | default = "state",
  repository_id | NonEmptyString,
  repository_root | RelativePath,
  scanner_output | RelativePath,
  tigerstyle_fixture | RelativePath,
  external_source | ExternalSourceKind | default = "normalized",
  external_artifact | RelativePath,
  external_report | RelativePath | default = "state/external/external-analysis-report.json",
  extraction_candidates | RelativePath | default = "state/extraction/extraction-candidates.json",
  tigerstyle_findings | RelativePath | default = "state/tigerstyle/tigerstyle-findings.json",
  vericoder_trajectory | RelativePath | optional,
  vericoder_trajectory_digest | Sha256Digest | optional,
  selected_text_digest | Sha256Digest | optional,
  max_external_artifact_bytes | Positive | default = 65536,
  max_radar_artifact_bytes | Positive | default = 1048576,
  max_dashboard_candidate_ids | Positive | default = 8,
  tigerstyle_policy | TigerstylePolicy | default = {
    profile = "BoundaryFirst",
    max_error_findings = 1,
    max_warning_findings = 3,
    fail_on_tool_failure = true,
  },
}
in
let path_join : String -> String -> String = fun base rel => "%{base}/%{rel}" in
let mk_pipeline = fun model => {
    local | not_exported = {
      output_dir = model.output_dir,
      config_dir = path_join model.output_dir model.config_dir,
      state_dir = path_join model.output_dir model.state_dir,
      fixture_dir = path_join model.output_dir model.fixture_dir,
      scanner_output_path = path_join model.output_dir model.scanner_output,
      tigerstyle_fixture_path = path_join model.output_dir model.tigerstyle_fixture,
      repository_root_path = path_join model.output_dir model.repository_root,
      external_artifact_path = path_join model.output_dir model.external_artifact,
      external_report_path = path_join model.output_dir model.external_report,
      extraction_candidates_path = path_join model.output_dir model.extraction_candidates,
      tigerstyle_findings_path = path_join model.output_dir model.tigerstyle_findings,
    },
    configs = {
      extraction_radar = {
        scanner_output_path = local.scanner_output_path,
      },
      tigerstyle_radar = {
        repository_root = local.repository_root_path,
        fixture_path = local.tigerstyle_fixture_path,
        command_args = ["cargo", "tigerstyle", "check", "--output-format", "json"],
        tool_version = "nickel-pipeline-fixture",
        policy = model.tigerstyle_policy,
      },
      external_analysis = {
        artifact_paths = [local.external_artifact_path],
        max_artifact_bytes = model.max_external_artifact_bytes,
      },
      radar_correlate = {
        extraction_candidates_path = local.extraction_candidates_path,
        tigerstyle_findings = [
          {
            repository_id = model.repository_id,
            path = local.tigerstyle_findings_path,
          },
        ],
        external_analysis = [
          {
            path = local.external_artifact_path,
          },
        ],
        max_artifact_bytes = model.max_radar_artifact_bytes,
        max_dashboard_candidate_ids = model.max_dashboard_candidate_ids,
      },
    },
    manifest = {
      schema_version = "remora.nickel-pipeline.v1",
      contract_authority = {
        owner = "nickel",
        mode = "nickel-only",
        policy = "external pipeline/dashboard-facing contracts are declared in this Nickel manifest; Rust may emit and validate runtime receipts but must not introduce parallel JSON Schema contract exports",
        prohibited_parallel_formats = ["json-schema"],
      },
      output_dir = local.output_dir,
      config_dir = local.config_dir,
      state_dir = local.state_dir,
      external_source = model.external_source,
      config_exports = [
        { kind = "extraction-radar", field = "configs.extraction_radar", path = path_join local.config_dir "extraction-radar.json" },
        { kind = "tigerstyle-radar", field = "configs.tigerstyle_radar", path = path_join local.config_dir "tigerstyle-radar.json" },
        { kind = "external-analysis", field = "configs.external_analysis", path = path_join local.config_dir "external-analysis.json" },
        { kind = "radar-correlate", field = "configs.radar_correlate", path = path_join local.config_dir "radar-correlate.json" },
      ],
      lint_order = ["extraction-radar", "tigerstyle-radar", "external-analysis", "radar-correlate"],
      vericoder_wrapper = if model.external_source == "vericoder-wrapper" then {
        trajectory_path = path_join model.output_dir model.vericoder_trajectory,
        trajectory_digest = model.vericoder_trajectory_digest,
        selected_text_digest = model.selected_text_digest,
      } else null,
    },
  }
in
{
  contracts = {
    positive = Positive,
    non_negative = NonNegative,
    non_empty_string = NonEmptyString,
    relative_path = RelativePath,
    sha256_digest = Sha256Digest,
    external_source_kind = ExternalSourceKind,
    tigerstyle_policy = TigerstylePolicy,
    pipeline_model = PipelineModel,
  },
  make_pipeline = mk_pipeline,
}
