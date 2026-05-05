let { contracts, make_pipeline } = import "../pipeline-schema.ncl" in
let model = {
  output_dir = "target/nickel-pipeline-demo",
  repository_id = "repo-a",
  repository_root = "fixtures/repo-a",
  scanner_output = "fixtures/extraction-scanner.json",
  tigerstyle_fixture = "fixtures/tigerstyle.ndjson",
  external_artifact = "fixtures/external-analysis-artifact.json",
  external_report = "state/external/external-analysis-report.json",
  extraction_candidates = "state/extraction/extraction-candidates.json",
  tigerstyle_findings = "state/tigerstyle/tigerstyle-findings.json",
  tigerstyle_policy = {
    profile = "boundary-first",
    fail_on_error_count = 1,
    fail_on_warning_count = 3,
  },
} | contracts.pipeline_model in
make_pipeline model
