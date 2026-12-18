let { contracts, make_pipeline } = import "../pipeline-schema.ncl" in
let model = {
  output_dir = "target/nickel-pipeline-demo",
  repository_id = "repo-a",
  repository_root = "fixtures/repo-a",
  scanner_output = "fixtures/extraction-scanner.json",
  tigerstyle_fixture = "fixtures/tigerstyle.ndjson",
  external_source = "vericoder-wrapper",
  external_artifact = "fixtures/external-analysis-artifact.json",
  external_report = "state/external/external-analysis-report.json",
  extraction_candidates = "state/extraction/extraction-candidates.json",
  tigerstyle_findings = "state/tigerstyle/tigerstyle-findings.json",
  vericoder_trajectory = "fixtures/vericoder-trajectory-record.json",
  vericoder_trajectory_digest = "sha256:15f514ed226a95d21189b207c431e54e6bccf41de6ee9ee175d056df57903102",
  selected_text_digest = "sha256:not-a-digest",
} | contracts.pipeline_model in
make_pipeline model
