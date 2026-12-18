# Nickel-owned dashboard-facing artifact contract catalog.
# Rust remains authoritative for writing/validating runtime DTOs; this manifest is
# the mergeable external dashboard discovery contract and forbids parallel JSON
# Schema contract exports.
let NonEmptyString =
  std.contract.from_validator (fun value =>
    if std.is_string value && std.string.length value > 0 then
      'Ok
    else
      'Error { message = "expected a non-empty string" }
  )
in
let DashboardContract = {
  role | NonEmptyString,
  artifact_path | NonEmptyString,
  schema_version | NonEmptyString,
  producer_command | NonEmptyString,
}
in
let contracts = [
  {
    role = "extraction_radar_dashboard",
    artifact_path = "extraction-dashboard.json",
    schema_version = "remora.extraction-dashboard.v1",
    producer_command = "extraction-radar",
  },
  {
    role = "tigerstyle_radar_dashboard",
    artifact_path = "tigerstyle-dashboard.json",
    schema_version = "remora.tigerstyle-dashboard.v1",
    producer_command = "tigerstyle-radar",
  },
  {
    role = "radar_correlation_dashboard",
    artifact_path = "radar-correlation-dashboard.json",
    schema_version = "remora.radar-correlation-dashboard.v1",
    producer_command = "radar-correlate",
  },
  {
    role = "review_dashboard",
    artifact_path = "review-dashboard.json",
    schema_version = "remora.review-dashboard.v1",
    producer_command = "review-orchestrate",
  },
  {
    role = "review_schedule_rollup",
    artifact_path = "review-schedule-rollup.json",
    schema_version = "remora.review-schedule-rollup.v1",
    producer_command = "review-schedule",
  },
  {
    role = "review_schedule_index",
    artifact_path = "review-schedule-index.json",
    schema_version = "remora.review-schedule-index.v1",
    producer_command = "review-schedule",
  },
  {
    role = "review_schedule_summary",
    artifact_path = "review-schedule summarize",
    schema_version = "remora.review-schedule-summary.v1",
    producer_command = "review-schedule summarize",
  },
  {
    role = "review_schedule_status",
    artifact_path = "review-schedule status",
    schema_version = "remora.review-schedule-status.v1",
    producer_command = "review-schedule status",
  },
  {
    role = "review_schedule_last_status",
    artifact_path = "review-schedule-last-status.json",
    schema_version = "remora.review-schedule-last-status.v1",
    producer_command = "review-schedule status",
  },
] | Array DashboardContract
in
{
  manifest = {
    schema_version = "remora.dashboard-contracts.v1",
    contract_set_id = "remora-default-dashboard-contracts",
    contract_authority = {
      owner = "nickel",
      mode = "nickel-only",
      policy = "external dashboard-facing artifact contracts are declared in this Nickel manifest; Rust may emit and validate runtime receipts but must not introduce parallel JSON Schema contract exports",
      prohibited_parallel_formats = ["json-schema"],
    },
    manifest_field = "manifest",
    dashboard_contract_count = 9,
    dashboard_contracts = contracts,
  },
}
