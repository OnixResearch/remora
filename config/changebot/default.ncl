let { OperatorConfig } = import "schema.ncl" in
{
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
    publication_mode = "PatchSeries",
    require_hermes_for_major = true,
    isolate_security_updates = true,
    required_checks = [
      { command = "cargo check --workspace --all-targets" },
    ],
  },
  forge_capabilities = {
    draft_change_requests = false,
    labels = false,
    reviewers = false,
    status_checks = false,
    comments = false,
    inline_review_comments = false,
    review_submission = false,
    auto_merge = false,
    patch_series = true,
  },
  publication = {
    enabled = false,
    provider = null,
    forgejo = null,
    github = null,
  },
  review = {
    tone = "concise, evidence-backed, forge-neutral, actionable",
    min_confidence_to_comment = 80,
    escalate_on_low_confidence = true,
  },
  grouping = {
    separate_security_updates = true,
    max_updates_per_change_request = 4,
  },
  schedule = {
    enabled = false,
    max_runs_per_invocation = 1,
    retention_run_count = 8,
    repositories = [],
  },
} | OperatorConfig
