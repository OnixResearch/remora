let { OperatorConfig } = import "schema.ncl" in
let Exactly = fun expected label =>
  std.contract.from_validator (fun value =>
    if value == expected then
      'Ok
    else
      'Error { message = "dogfood fixture expected %{label}" }
  )
in
let SingleItem = fun label =>
  std.contract.from_validator (fun value =>
    if std.is_array value && std.array.length value == 1 then
      'Ok
    else
      'Error { message = "dogfood fixture expected exactly one %{label}" }
  )
in
let DogfoodReviewScheduleFixture = {
  publication = {
    enabled | Exactly false "publication.enabled=false",
    provider | Exactly null "publication.provider=null",
    forgejo | Exactly null "publication.forgejo=null",
    github | Exactly null "publication.github=null",
    ..
  },
  schedule = {
    enabled | Exactly true "schedule.enabled=true",
    max_runs_per_invocation | Exactly 1 "schedule.max_runs_per_invocation=1",
    retention_run_count | std.contract.from_validator (fun value =>
      if std.is_number value && std.number.is_integer value && value >= 1 && value <= 8 then
        'Ok
      else
        'Error { message = "dogfood fixture retention must be between 1 and 8" }
    ),
    repositories | SingleItem "scheduled repository" | Array {
      discover_open_change_requests | Exactly false "discover_open_change_requests=false",
      discovery_base_branch | Exactly null "discovery_base_branch=null",
      discovery_limit | Exactly 0 "discovery_limit=0",
      change_requests | SingleItem "change request",
      forgejo | Exactly null "forgejo=null",
      github | {
        token_env | Exactly "REMORA_GITHUB_TOKEN_NOT_SET" "non-secret token_env sentinel",
        max_response_bytes | std.contract.from_validator (fun value =>
          if std.is_number value && std.number.is_integer value && value > 0 && value <= 16384 then
            'Ok
          else
            'Error { message = "dogfood fixture max_response_bytes must be <= 16384" }
        ),
        ..
      },
      ..
    },
    ..
  },
  ..
}
in
{
  contract_authority = {
    owner = "nickel",
    mode = "nickel-only",
    policy = "external operator/dashboard-facing contracts are declared in this Nickel config; Rust may emit and validate runtime receipts but must not introduce parallel JSON Schema contract exports",
    prohibited_parallel_formats = ["json-schema"],
  },
  bounds = {
    max_repositories = 16,
    max_manifests = 64,
    max_candidates = 128,
    max_update_batch_size = 4,
    max_retry_attempts = 2,
    max_repair_attempts = 1,
    max_release_note_context_bytes = 65536,
    max_generated_diff_bytes = 524288,
    max_review_files = 64,
    max_review_hunks = 256,
    max_review_lines = 4096,
    max_review_comments = 32,
    max_ci_log_context_bytes = 65536,
    max_queued_change_requests = 16,
  },
  update_policy = {
    publication_mode = "DraftChangeRequest",
    require_hermes_for_major = true,
    isolate_security_updates = true,
    required_checks = [
      { command = "cargo check --workspace --all-targets" },
    ],
  },
  forge_capabilities = {
    draft_change_requests = true,
    labels = true,
    reviewers = true,
    status_checks = true,
    comments = true,
    inline_review_comments = true,
    review_submission = true,
    auto_merge = true,
    patch_series = false,
  },
  publication = {
    enabled = false,
    provider = null,
    forgejo = null,
    github = null,
  },
  reasoning = {
    cli = "clankers",
    binary = "clankers",
    model = null,
    provider = null,
    toolsets = null,
    timeout_secs = null,
    max_stdout_bytes = null,
    max_stderr_bytes = null,
  },
  review = {
    tone = "concise, evidence-backed, forge-neutral",
    min_confidence_to_comment = 80,
    escalate_on_low_confidence = true,
  },
  grouping = {
    separate_security_updates = true,
    max_updates_per_change_request = 4,
  },
  schedule = {
    enabled = true,
    max_runs_per_invocation = 1,
    retention_run_count = 2,
    summary_fail_on = [],
    repositories = [
      {
        provider = "GitHub",
        forgejo = null,
        github = {
          api_base_url = "https://api.github.com",
          owner = "local",
          repository = "remora",
          base_branch = "main",
          head_branch = "remora/dogfood",
          token_env = "REMORA_GITHUB_TOKEN_NOT_SET",
          max_response_bytes = 16384,
        },
        reasoning = null,
        summary_fail_on = [],
        discover_open_change_requests = false,
        discovery_base_branch = null,
        discovery_limit = 0,
        change_requests = ["dogfood-1"],
      },
    ],
  },
} | OperatorConfig | DogfoodReviewScheduleFixture
