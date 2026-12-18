# Nickel schema for remora operator policy.
# Export this to JSON and pass it to `remora config --input` or
# `remora plan --config`.
let Positive =
  std.contract.from_validator (fun value =>
    if std.is_number value && std.number.is_integer value && value > 0 then
      'Ok
    else
      'Error { message = "expected a positive integer" }
  )
in
let Confidence =
  std.contract.from_validator (fun value =>
    if std.is_number value && std.number.is_integer value && value >= 0 && value <= 100 then
      'Ok
    else
      'Error { message = "expected an integer confidence between 0 and 100" }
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
let PublicationMode =
  std.contract.any_of [
    (std.contract.from_predicate (fun value => value == "DraftChangeRequest")),
    (std.contract.from_predicate (fun value => value == "ReadyChangeRequest")),
    (std.contract.from_predicate (fun value => value == "PatchSeries")),
  ]
in
let ProviderKind =
  std.contract.any_of [
    (std.contract.from_predicate (fun value => value == null)),
    (std.contract.from_predicate (fun value => value == "Forgejo")),
    (std.contract.from_predicate (fun value => value == "Gitea")),
    (std.contract.from_predicate (fun value => value == "GitHub")),
  ]
in
let ScheduledProviderKind =
  std.contract.any_of [
    (std.contract.from_predicate (fun value => value == "Forgejo")),
    (std.contract.from_predicate (fun value => value == "Gitea")),
    (std.contract.from_predicate (fun value => value == "GitHub")),
  ]
in
let ReasoningCliProfile =
  std.contract.from_predicate (fun value => value == "clankers")
in
let OptionalNonEmptyString =
  std.contract.any_of [
    (std.contract.from_predicate (fun value => value == null)),
    NonEmptyString,
  ]
in
let OptionalPositive =
  std.contract.any_of [
    (std.contract.from_predicate (fun value => value == null)),
    Positive,
  ]
in
let ReasoningFallbackProfile =
  std.contract.any_of [
    (std.contract.from_predicate (fun value => value == "qwen36-local")),
    (std.contract.from_predicate (fun value => value == "qwen36_local")),
  ]
in
let ReasoningEnvVar = {
  name | NonEmptyString,
  value | NonEmptyString,
}
in
let ForgejoPublicationConfig =
  std.contract.any_of [
    (std.contract.from_predicate (fun value => value == null)),
    {
      api_base_url | NonEmptyString,
      owner | NonEmptyString,
      repository | NonEmptyString,
      base_branch | NonEmptyString,
      head_branch | NonEmptyString,
      token_env | NonEmptyString,
      max_response_bytes | Positive,
    },
  ]
in
let ScheduleSummaryFailOnSelector =
  std.contract.any_of [
    (std.contract.from_predicate (fun value => value == "failed")),
    (std.contract.from_predicate (fun value => value == "pre_run_failure")),
    (std.contract.from_predicate (fun value => value == "config_error")),
    (std.contract.from_predicate (fun value => value == "lock_contention")),
    (std.contract.from_predicate (fun value => value == "provider_failure")),
    (std.contract.from_predicate (fun value => value == "child_review_failure")),
    (std.contract.from_predicate (fun value => value == "other")),
  ]
in
let ReasoningConfig = {
  cli | ReasoningCliProfile,
  binary | NonEmptyString,
  model | OptionalNonEmptyString,
  provider | OptionalNonEmptyString,
  toolsets | OptionalNonEmptyString,
  timeout_secs | OptionalPositive,
  max_stdout_bytes | OptionalPositive,
  max_stderr_bytes | OptionalPositive,
  env_vars | Array ReasoningEnvVar | default = [],
  isolated_home | Bool | default = false,
  fallbacks | Array ReasoningFallbackProfile | default = [],
}
in
let ReasoningProfilesConfig = {
  qwen36_local | ReasoningConfig | optional,
}
in
let OptionalReasoningConfig =
  std.contract.any_of [
    (std.contract.from_predicate (fun value => value == null)),
    ReasoningConfig,
  ]
in
{
  OperatorConfig = {
    contract_authority
      | {
        owner | NonEmptyString,
        mode | NonEmptyString,
        policy | NonEmptyString,
        prohibited_parallel_formats | Array NonEmptyString,
      },
    bounds
      | {
        max_repositories | Positive,
        max_manifests | Positive,
        max_candidates | Positive,
        max_update_batch_size | Positive,
        max_retry_attempts | Positive,
        max_repair_attempts | Positive,
        max_release_note_context_bytes | Positive,
        max_generated_diff_bytes | Positive,
        max_review_files | Positive,
        max_review_hunks | Positive,
        max_review_lines | Positive,
        max_review_comments | Positive,
        max_ci_log_context_bytes | Positive,
        max_queued_change_requests | Positive,
      },
    update_policy
      | {
        publication_mode | PublicationMode,
        require_hermes_for_major | Bool,
        isolate_security_updates | Bool,
        required_checks | Array { command | NonEmptyString },
      },
    forge_capabilities
      | {
        draft_change_requests | Bool,
        labels | Bool,
        reviewers | Bool,
        status_checks | Bool,
        comments | Bool,
        inline_review_comments | Bool,
        review_submission | Bool,
        auto_merge | Bool,
        patch_series | Bool,
      },
    publication
      | {
        enabled | Bool,
        provider | ProviderKind,
        forgejo | ForgejoPublicationConfig,
        github | ForgejoPublicationConfig,
      },
    reasoning
      | ReasoningConfig,
    reasoning_profiles
      | ReasoningProfilesConfig | default = {},
    review
      | {
        tone | NonEmptyString,
        min_confidence_to_comment | Confidence,
        escalate_on_low_confidence | Bool,
      },
    grouping
      | {
        separate_security_updates | Bool,
        max_updates_per_change_request | Positive,
      },
    schedule
      | {
        enabled | Bool,
        max_runs_per_invocation | Positive,
        retention_run_count | NonNegative,
        summary_fail_on | Array ScheduleSummaryFailOnSelector,
        repositories | Array {
          provider | ScheduledProviderKind,
          forgejo | ForgejoPublicationConfig,
          github | ForgejoPublicationConfig,
          reasoning | OptionalReasoningConfig | default = null,
          reasoning_profile | OptionalNonEmptyString | default = null,
          summary_fail_on | Array ScheduleSummaryFailOnSelector | default = [],
          discover_open_change_requests | Bool,
          discovery_base_branch | std.contract.any_of [
            (std.contract.from_predicate (fun value => value == null)),
            NonEmptyString,
          ],
          discovery_limit | NonNegative,
          change_requests | Array NonEmptyString,
        },
      },
  },
}
