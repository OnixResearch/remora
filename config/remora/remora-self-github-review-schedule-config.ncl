let { OperatorConfig } = import "schema.ncl" in
let Exactly = fun expected label =>
  std.contract.from_validator (fun value =>
    if value == expected then
      'Ok
    else
      'Error { message = "remora self GitHub schedule expected %{label}" }
  )
in
let BoundedDiscoveryLimit = std.contract.from_validator (fun value =>
  if std.is_number value && std.number.is_integer value && value >= 1 && value <= 8 then
    'Ok
  else
    'Error { message = "remora self GitHub schedule discovery_limit must be between 1 and 8" }
)
in
let RemoraSelfGithubReportOnly = {
  publication = {
    enabled | Exactly false "publication.enabled=false",
    provider | Exactly null "publication.provider=null",
    forgejo | Exactly null "publication.forgejo=null",
    github | Exactly null "publication.github=null",
    ..
  },
  reasoning = {
    cli | Exactly "clankers" "reasoning.cli=clankers",
    binary | Exactly "../clankers/target/debug/clankers" "reasoning.binary=../clankers/target/debug/clankers",
    model | Exactly "openai-codex/gpt-5.3-codex" "reasoning.model=openai-codex/gpt-5.3-codex",
    provider | Exactly "openai-codex" "reasoning.provider=openai-codex",
    fallbacks | Exactly ["qwen36-local"] "reasoning.fallbacks=qwen36-local",
    ..
  },
  schedule = {
    enabled | Exactly true "schedule.enabled=true",
    max_runs_per_invocation | std.contract.from_validator (fun value =>
      if std.is_number value && std.number.is_integer value && value >= 1 && value <= 4 then
        'Ok
      else
        'Error { message = "remora self GitHub schedule max_runs_per_invocation must be between 1 and 4" }
    ),
    repositories | std.contract.from_validator (fun value =>
      if std.is_array value && std.array.length value == 1 then
        'Ok
      else
        'Error { message = "remora self GitHub schedule expected exactly one repository" }
    ) | Array {
      provider | Exactly "GitHub" "provider=GitHub",
      forgejo | Exactly null "forgejo=null",
      discover_open_change_requests | Exactly true "discover_open_change_requests=true",
      discovery_base_branch | Exactly "main" "discovery_base_branch=main",
      discovery_limit | BoundedDiscoveryLimit,
      change_requests | std.contract.from_validator (fun value =>
        if std.is_array value && std.array.length value == 0 then
          'Ok
        else
          'Error { message = "remora self GitHub schedule should discover open change requests instead of hard-coding them" }
      ),
      github | {
        api_base_url | Exactly "https://api.github.com" "github.api_base_url=https://api.github.com",
        owner | Exactly "OnixResearch" "github.owner=OnixResearch",
        repository | Exactly "remora" "github.repository=remora",
        base_branch | Exactly "main" "github.base_branch=main",
        token_env | Exactly "REMORA_GITHUB_TOKEN" "github.token_env=REMORA_GITHUB_TOKEN",
        ..
      },
      reasoning | {
        cli | Exactly "clankers" "repository.reasoning.cli=clankers",
        binary | Exactly "../clankers/target/debug/clankers" "repository.reasoning.binary=../clankers/target/debug/clankers",
        model | Exactly "openai-codex/gpt-5.3-codex" "repository.reasoning.model=openai-codex/gpt-5.3-codex",
        provider | Exactly "openai-codex" "repository.reasoning.provider=openai-codex",
        fallbacks | Exactly ["qwen36-local"] "repository.reasoning.fallbacks=qwen36-local",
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
    max_repositories = 4,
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
    max_review_comments = 256,
    max_ci_log_context_bytes = 65536,
    max_queued_change_requests = 8,
  },
  update_policy = {
    publication_mode = "DraftChangeRequest",
    require_hermes_for_major = false,
    isolate_security_updates = true,
    required_checks = [
      { command = "nix build .#checks.x86_64-linux.dogfood-review-gaps --no-link -L" },
      { command = "nix build .#checks.x86_64-linux.reasoning-feature-matrix --no-link -L" },
    ],
  },
  forge_capabilities = {
    draft_change_requests = true,
    labels = true,
    reviewers = false,
    status_checks = true,
    comments = true,
    inline_review_comments = true,
    review_submission = true,
    auto_merge = false,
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
    binary = "../clankers/target/debug/clankers",
    model = "openai-codex/gpt-5.3-codex",
    provider = "openai-codex",
    toolsets = "terminal,file",
    timeout_secs = 600,
    max_stdout_bytes = 65536,
    max_stderr_bytes = 16384,
    fallbacks = ["qwen36-local"],
  },
  review = {
    tone = "concise, evidence-backed, Remora-self-dogfood-aware",
    min_confidence_to_comment = 85,
    escalate_on_low_confidence = true,
  },
  grouping = {
    separate_security_updates = true,
    max_updates_per_change_request = 4,
  },
  schedule = {
    enabled = true,
    max_runs_per_invocation = 2,
    retention_run_count = 8,
    summary_fail_on = [
      "failed",
      "provider_failure",
      "child_review_failure",
      "pre_run_failure",
    ],
    repositories = [
      {
        provider = "GitHub",
        forgejo = null,
        github = {
          api_base_url = "https://api.github.com",
          owner = "OnixResearch",
          repository = "remora",
          base_branch = "main",
          head_branch = "remora/self-github-report-only",
          token_env = "REMORA_GITHUB_TOKEN",
          max_response_bytes = 131072,
        },
        reasoning = {
          cli = "clankers",
          binary = "../clankers/target/debug/clankers",
          model = "openai-codex/gpt-5.3-codex",
          provider = "openai-codex",
          toolsets = "terminal,file",
          timeout_secs = 600,
          max_stdout_bytes = 65536,
          max_stderr_bytes = 16384,
          fallbacks = ["qwen36-local"],
        },
        summary_fail_on = ["failed", "provider_failure", "child_review_failure"],
        discover_open_change_requests = true,
        discovery_base_branch = "main",
        discovery_limit = 4,
        change_requests = [],
      },
    ],
  },
} | OperatorConfig | RemoraSelfGithubReportOnly
