# Nickel schema and generator for Remora review-product artifact templates.
# Nickel owns human-authored, mergeable operator template policy here; Rust
# review-product DTO validation and artifact writers remain authoritative.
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
    if std.is_string value
    && std.string.length value > 0
    && !(std.string.is_match "^/" value)
    && !(std.string.is_match "(^|/)\\.\\.(/|$)" value) then
      'Ok
    else
      'Error { message = "expected a non-empty workspace-relative path without parent traversal" }
  )
in
let ArtifactKind =
  std.contract.any_of [
    (std.contract.from_predicate (fun value => value == "report")),
    (std.contract.from_predicate (fun value => value == "surface")),
    (std.contract.from_predicate (fun value => value == "knowledge")),
    (std.contract.from_predicate (fun value => value == "walkthrough")),
    (std.contract.from_predicate (fun value => value == "lifecycle")),
    (std.contract.from_predicate (fun value => value == "finishing-touch")),
    (std.contract.from_predicate (fun value => value == "analyzer-catalog")),
    (std.contract.from_predicate (fun value => value == "issue-workflow")),
  ]
in
let ArtifactSpec = {
  id | NonEmptyString,
  kind | ArtifactKind,
  path | RelativePath,
  required | Bool | default = true,
}
in
let ReviewProductTemplateModel = {
  state_dir | RelativePath | default = "target/review-product-state",
  template_id | NonEmptyString | default = "default-review-product-template",
  report_command | NonEmptyString | default = "remora review-product-report --state-dir <state-dir> [--review-state-dir <review-state-dir>]",
  summary_command | NonEmptyString | default = "remora review-product summarize --state-dir <state-dir>",
}
in
let path_join : String -> String -> String = fun base rel => "%{base}/%{rel}" in
let artifact = fun state_dir artifact_id artifact_kind file =>
  {
    id = artifact_id,
    kind = artifact_kind,
    path = path_join state_dir file,
    required = true,
  } | ArtifactSpec
in
let mk_review_product_template = fun model =>
  let model = model | ReviewProductTemplateModel in
  {
    artifact_specs = {
      review_product_report = artifact model.state_dir "review-product-report" "report" "review-product-report.json",
      product_surfaces = artifact model.state_dir "product-surfaces" "surface" "product-surfaces.json",
      knowledge_base = artifact model.state_dir "knowledge-base" "knowledge" "knowledge-base.json",
      walkthrough = artifact model.state_dir "walkthrough" "walkthrough" "walkthrough.json",
      reviewer_lifecycle = artifact model.state_dir "reviewer-lifecycle" "lifecycle" "reviewer-lifecycle.json",
      finishing_touches = artifact model.state_dir "finishing-touches" "finishing-touch" "finishing-touches.json",
      analyzer_catalog = artifact model.state_dir "analyzer-catalog" "analyzer-catalog" "analyzer-catalog.json",
      issue_workflow = artifact model.state_dir "issue-workflow" "issue-workflow" "issue-workflow.json",
    },
    manifest = {
      schema_version = "remora.review-product-template.v1",
      template_id = model.template_id,
      state_dir = model.state_dir,
      report_command = model.report_command,
      contract_authority = {
        owner = "nickel",
        mode = "nickel-only",
        policy = "external dashboard and review-product contracts are declared in this Nickel manifest; Rust may emit and validate runtime receipts but must not introduce parallel JSON Schema contract exports",
        prohibited_parallel_formats = ["json-schema"],
      },
      summary_contract = {
        schema_version = "remora.review-product-summary.v1",
        command = "review-product summarize",
        run_command = model.summary_command,
        dashboard_role = "review_product_summary",
        source_field = "state_dir",
        allowed_statuses = ["pass", "missing-artifacts"],
        required_fields = [
          "command",
          "status",
          "schema_version",
          "state_dir",
          "review_product_report_path",
          "input_source",
          "artifact_count",
          "surface_count",
          "declared_artifact_count",
          "present_artifact_count",
          "missing_artifact_count",
          "missing_artifact_paths",
        ],
      },
      dashboard_inputs = [
        {
          role = "review_product_report",
          source_field = "review_product_report_path",
          schema = "remora.review-product.v1",
        },
        {
          role = "review_product_template",
          source_field = "review_product_template_path",
          schema = "remora.review-product-template.v1",
        },
        {
          role = "review_product_summary",
          source_field = "state_dir",
          schema = "remora.review-product-summary.v1",
        },
      ],
      input_modes = ["sample", "review-state-dir"],
      artifact_order = [
        "review-product-report",
        "product-surfaces",
        "knowledge-base",
        "walkthrough",
        "reviewer-lifecycle",
        "finishing-touches",
        "analyzer-catalog",
        "issue-workflow",
      ],
      artifacts = [
        artifact_specs.review_product_report,
        artifact_specs.product_surfaces,
        artifact_specs.knowledge_base,
        artifact_specs.walkthrough,
        artifact_specs.reviewer_lifecycle,
        artifact_specs.finishing_touches,
        artifact_specs.analyzer_catalog,
        artifact_specs.issue_workflow,
      ],
    },
  }
in
{
  contracts = {
    non_empty_string = NonEmptyString,
    relative_path = RelativePath,
    artifact_kind = ArtifactKind,
    artifact_spec = ArtifactSpec,
    review_product_template_model = ReviewProductTemplateModel,
  },
  make_review_product_template = mk_review_product_template,
}
