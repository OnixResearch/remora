let { contracts, make_pipeline } = import "pipeline-schema.ncl" in
let model = {
  output_dir = "target/nickel-pipeline-demo",
  fixture_dir = "fixtures",
  config_dir = "configs",
  state_dir = "state",
  repository_id = "repo-a",
  repository_root = "fixtures/repo-a",
  scanner_output = "fixtures/extraction-scanner.json",
  tigerstyle_fixture = "fixtures/tigerstyle.ndjson",
  external_source = "normalized",
  external_artifact = "fixtures/external-analysis-artifact.json",
  external_report = "state/external/external-analysis-report.json",
  extraction_candidates = "state/extraction/extraction-candidates.json",
  tigerstyle_findings = "state/tigerstyle/tigerstyle-findings.json",
  max_external_artifact_bytes = 65536,
  max_radar_artifact_bytes = 1048576,
  max_dashboard_candidate_ids = 8,
  tigerstyle_policy = {
    profile = "BoundaryFirst",
    max_error_findings = 1,
    max_warning_findings = 3,
    fail_on_tool_failure = true,
  },
} | contracts.pipeline_model in
make_pipeline model
