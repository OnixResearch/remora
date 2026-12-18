fn radar_correlation_overlaps_artifact(
    report: &RadarCorrelationReport,
) -> Result<RadarCorrelationOverlapsArtifact> {
    Ok(RadarCorrelationOverlapsArtifact {
        command: "radar-correlate".to_owned(),
        overlap_count: bounded_u32(report.overlaps.len())?,
        overlaps: report.overlaps.clone(),
    })
}

fn run_operator_stint(args: &[String]) -> Result<String> {
    if args.first().is_some_and(|arg| arg == "sample") {
        let sample_args = args.get(1..).ok_or(remora_core::Error::InvalidPolicy {
            field: "argument",
            reason: "missing operator-stint sample arguments".to_owned(),
        })?;
        return run_operator_stint_sample(sample_args);
    }

    let options = parse_options(args)?;
    let is_dry_run = options.has_flag("--dry-run");
    let should_execute = options.has_flag("--execute");
    if is_dry_run == should_execute {
        return invalid_policy(
            "operator_stint.mode",
            "operator-stint requires exactly one of --dry-run or --execute",
        );
    }
    let input_path = require_path(&options, "--input")?;
    let state_dir = require_path(&options, "--state-dir")?;
    let stint: OperatorStint = read_json_file(&input_path)?;
    let bounds = OperatorBounds::conservative_default();
    stint.validate(bounds)?;
    fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "operator_stint.state_dir",
        reason: error.to_string(),
    })?;
    let operator_stint_path = state_dir.join(OPERATOR_STINT_FILE);
    let repo_resume_path = state_dir.join(REPO_RESUME_FILE);
    let verification_receipts_path = state_dir.join(VERIFICATION_RECEIPTS_FILE);
    let delegation_receipts_path = state_dir.join(DELEGATION_RECEIPTS_FILE);
    let post_run_review_path = state_dir.join(POST_RUN_REVIEW_FILE);
    write_json_file(&operator_stint_path, &stint)?;
    write_json_file(&repo_resume_path, &stint.repository)?;
    write_json_file(
        &verification_receipts_path,
        &VerificationReceiptsArtifact {
            schema_version: "remora.verification-receipts.v1".to_owned(),
            receipts: stint.receipts.clone(),
            verified_commit: stint.verified_commit.clone(),
        },
    )?;
    write_json_file(
        &delegation_receipts_path,
        &DelegationReceiptsArtifact {
            schema_version: "remora.delegation-receipts.v1".to_owned(),
            delegation_receipts: stint.delegation_receipts.clone(),
        },
    )?;
    let post_run_review = stint
        .post_run_review
        .clone()
        .unwrap_or_else(|| default_post_run_review_from_stint(&stint));
    post_run_review.validate(bounds)?;
    write_json_file(&post_run_review_path, &post_run_review)?;
    let report = OperatorStintArtifactsReport {
        command: "operator-stint".to_owned(),
        mode: if should_execute { "execute" } else { "dry-run" }.to_owned(),
        state_dir: state_dir.display().to_string(),
        operator_stint_path: operator_stint_path.display().to_string(),
        repo_resume_path: repo_resume_path.display().to_string(),
        verification_receipts_path: verification_receipts_path.display().to_string(),
        delegation_receipts_path: delegation_receipts_path.display().to_string(),
        post_run_review_path: post_run_review_path.display().to_string(),
        receipt_count: bounded_u32(stint.receipts.len())?,
        delegation_receipt_count: bounded_u32(stint.delegation_receipts.len())?,
    };
    to_json(&report)
}

fn run_operator_stint_sample(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let stint = operator_stint_sample_from_options(&options)?;
    stint.validate(OperatorBounds::conservative_default())?;
    if let Some(output_path) = options.path_value("--output")? {
        write_json_file(&output_path, &stint)?;
        let report = OperatorStintSampleReport {
            command: "operator-stint sample".to_owned(),
            mode: "write".to_owned(),
            output_path: Some(output_path.display().to_string()),
            sample: stint,
        };
        to_json(&report)
    } else {
        to_json(&stint)
    }
}

fn operator_stint_sample_from_options(options: &ParsedOptions<'_>) -> Result<OperatorStint> {
    let repository = RepositoryRef {
        forge: parse_forge_kind(options.string_value("--forge").unwrap_or("plain-git"))?,
        owner: options
            .string_value("--owner")
            .unwrap_or("local")
            .to_owned(),
        name: options
            .string_value("--repo-name")
            .unwrap_or("remora")
            .to_owned(),
        default_branch: BranchName {
            value: options
                .string_value("--default-branch")
                .or_else(|| options.string_value("--branch"))
                .unwrap_or("main")
                .to_owned(),
        },
    };
    let branch = options
        .string_value("--branch")
        .unwrap_or("main")
        .to_owned();
    let head_ref = options
        .string_value("--head-ref")
        .unwrap_or("HEAD")
        .to_owned();
    let objective = options
        .string_value("--objective")
        .unwrap_or("dogfood operator stint artifacts")
        .to_owned();
    let verification_command = options
        .string_value("--verification-command")
        .unwrap_or("git status --short --branch && openspec list")
        .to_owned();
    let next_step = options
        .string_value("--next-step")
        .unwrap_or(
            "run operator-stint --input <sample.json> --state-dir <operator-state> --dry-run",
        )
        .to_owned();
    let receipt_id = "sample-verification".to_owned();
    let verification_receipt = SideEffectReceipt {
        id: receipt_id.clone(),
        kind: SideEffectKind::Verification,
        status: ReceiptStatus::Success,
        evidence: vec![remora_core::ReceiptEvidence::CommandStatus {
            command_summary: verification_command.clone(),
            exit_code: 0,
        }],
        artifacts: Vec::new(),
        reason_code: None,
    };
    Ok(OperatorStint {
        id: options
            .string_value("--id")
            .unwrap_or("operator-stint-sample")
            .to_owned(),
        objective,
        workflow: remora_core::WorkflowKind::CodeReview,
        repository: remora_core::RepoResumePacket {
            repository,
            branch,
            head_ref: Some(head_ref.clone()),
            dirty_state: DirtyState::Clean,
            active_openspec_changes: Vec::new(),
            latest_dashboard_artifacts: Vec::new(),
        },
        budget: remora_core::BudgetState {
            tool_calls_used: options.u32_value("--tool-calls-used")?.unwrap_or(1),
            max_tool_calls: options.u32_value("--max-tool-calls")?.unwrap_or(64),
            context_bytes_used: options.u32_value("--context-bytes-used")?.unwrap_or(1024),
            max_context_bytes: options.u32_value("--max-context-bytes")?.unwrap_or(65_536),
            decision: BudgetDecision::Continue,
            reason_code: None,
        },
        receipts: vec![verification_receipt.clone()],
        delegation_receipts: Vec::new(),
        verified_commit: Some(VerifiedCommitReceipt {
            status: ReceiptStatus::Success,
            commit_hash: Some(head_ref),
            pushed_remote: options.string_value("--pushed-remote").map(str::to_owned),
            pushed_ref: options.string_value("--pushed-ref").map(str::to_owned),
            verification_receipts: vec![verification_receipt],
        }),
        post_run_review: Some(PostRunReviewSummary {
            outcome: StintOutcome::Completed,
            changed_summary: "sample input generated; no repository mutation performed".to_owned(),
            verification_summary: format!(
                "sample verification placeholder: {verification_command}"
            ),
            dirty_state: DirtyState::Clean,
            commit_status: ReceiptStatus::Success,
            push_status: if options.string_value("--pushed-remote").is_some()
                && options.string_value("--pushed-ref").is_some()
            {
                ReceiptStatus::Success
            } else {
                ReceiptStatus::Pending
            },
            next_step,
            reason_code: None,
            policy_suggestions: vec![remora_core::PolicySuggestion {
                target_scope: "operator dogfood ergonomics".to_owned(),
                rationale:
                    "sample generated by operator-stint sample to avoid hand-authored DTO JSON"
                        .to_owned(),
                supporting_receipts: vec![receipt_id],
            }],
        }),
    })
}

fn parse_forge_kind(value: &str) -> Result<ForgeKind> {
    match value {
        "github" => Ok(ForgeKind::GitHub),
        "gitlab" => Ok(ForgeKind::GitLab),
        "forgejo" => Ok(ForgeKind::Forgejo),
        "gitea" => Ok(ForgeKind::Gitea),
        "aspen" => Ok(ForgeKind::Aspen),
        "plain-git" | "plain_git" => Ok(ForgeKind::PlainGit),
        "other" => Ok(ForgeKind::Other),
        unknown => invalid_policy("--forge", format!("unsupported forge `{unknown}`")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct OperatorStintSampleReport {
    command: String,
    mode: String,
    output_path: Option<String>,
    sample: OperatorStint,
}

fn default_post_run_review_from_stint(stint: &OperatorStint) -> PostRunReviewSummary {
    let verification_success = stint.receipts.iter().any(|receipt| {
        receipt.kind == SideEffectKind::Verification && receipt.status == ReceiptStatus::Success
    });
    PostRunReviewSummary {
        outcome: if verification_success {
            StintOutcome::Completed
        } else {
            StintOutcome::Checkpointed
        },
        changed_summary: "operator stint artifacts persisted".to_owned(),
        verification_summary: if verification_success {
            "at least one successful verification receipt was present".to_owned()
        } else {
            "no successful verification receipt was present".to_owned()
        },
        dirty_state: stint.repository.dirty_state,
        commit_status: stint
            .verified_commit
            .as_ref()
            .map_or(ReceiptStatus::Pending, |receipt| receipt.status),
        push_status: if stint
            .verified_commit
            .as_ref()
            .is_some_and(|receipt| receipt.pushed_remote.is_some() && receipt.pushed_ref.is_some())
        {
            ReceiptStatus::Success
        } else {
            ReceiptStatus::Pending
        },
        next_step: "inspect operator status because persisted receipts are now available"
            .to_owned(),
        reason_code: None,
        policy_suggestions: Vec::new(),
    }
}

fn run_review_schedule(args: &[String]) -> Result<String> {
    if args.first().is_some_and(|arg| arg == "summarize") {
        let summarize_args = args.get(1..).ok_or(remora_core::Error::InvalidPolicy {
            field: "argument",
            reason: "missing review-schedule summarize arguments".to_owned(),
        })?;
        return run_review_schedule_summarize(summarize_args);
    }
    if args.first().is_some_and(|arg| arg == "status") {
        let status_args = args.get(1..).ok_or(remora_core::Error::InvalidPolicy {
            field: "argument",
            reason: "missing review-schedule status arguments".to_owned(),
        })?;
        return run_review_schedule_status(status_args);
    }

    match run_review_schedule_invocation(args) {
        Ok(output) => Ok(output),
        Err(error) => {
            write_review_schedule_pre_run_failure_if_possible(args, &error);
            Err(error)
        }
    }
}

fn run_review_schedule_invocation(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let is_dry_run = options.has_flag("--dry-run");
    let should_execute = options.has_flag("--execute");
    match (is_dry_run, should_execute) {
        (true, true) | (false, false) => {
            return invalid_policy(
                "review_schedule.mode",
                "review-schedule requires exactly one of --dry-run or --execute",
            );
        }
        _ => {}
    }
    let state_dir = require_path(&options, "--state-dir")?;
    let config_path = require_path(&options, "--config")?;
    let config: OperatorConfig = read_json_file(&config_path)?;
    validate_operator_config(&config)?;
    if !config.schedule.enabled {
        return invalid_policy(
            "schedule.enabled",
            "review schedule must be enabled explicitly",
        );
    }
    fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "--state-dir",
        reason: error.to_string(),
    })?;
    let pre_run_failure_path = state_dir.join(REVIEW_SCHEDULE_PRE_RUN_FAILURE_FILE);
    let _ = fs::remove_file(&pre_run_failure_path);
    let lock_path = state_dir.join("review-schedule.lock");
    let _lock = ReviewScheduleLock::acquire(&lock_path)?;
    let runs_dir = state_dir.join("runs");
    fs::create_dir_all(&runs_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "review_schedule.runs_dir",
        reason: error.to_string(),
    })?;

    let publish_mode = parse_review_publish_stage_mode(&options)?;
    let hermes_mode = parse_reasoning_stage_mode(&options)?;
    let observed = observed_at_unix_ms(&options)?;
    let entries = scheduled_review_entries(&config, should_execute)?;
    let mut reports = Vec::new();
    let max_runs = config.schedule.max_runs_per_invocation as usize;
    let mut skipped = 0usize;
    for (index, entry) in entries.iter().enumerate() {
        if reports.len() >= max_runs {
            skipped = skipped.saturating_add(1);
            continue;
        }
        let run_dir = runs_dir.join(scheduled_run_dir_name(index, entry)?);
        fs::create_dir_all(&run_dir).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "review_schedule.run_dir",
            reason: error.to_string(),
        })?;
        let report = if is_dry_run {
            ReviewScheduleRunReport {
                provider: entry.repository.provider,
                repository: scheduled_repository_ref(entry),
                change_request_id: entry.change_request_id.clone(),
                reasoning_cli: scheduled_reasoning_cli_name(&config, entry)?,
                reasoning_primary_profile: scheduled_reasoning_primary_profile(&config, entry)?,
                reasoning_model: scheduled_reasoning_model(&config, entry)?,
                reasoning_provider: scheduled_reasoning_provider(&config, entry)?,
                reasoning_fallbacks: scheduled_reasoning_fallbacks(&config, entry)?,
                reasoning_report_path: None,
                reasoning_attempts: Vec::new(),
                reasoning_attempt_count: 0,
                reasoning_primary_attempt_count: 0,
                reasoning_fallback_attempt_count: 0,
                reasoning_accepted_attempt_index: None,
                reasoning_accepted_primary: false,
                reasoning_accepted_fallback: false,
                state_dir: run_dir.display().to_string(),
                status: "planned".to_owned(),
                failure_code: None,
                review_report_path: None,
                review_dashboard_path: None,
                error: None,
            }
        } else {
            run_scheduled_review_entry(
                &config,
                entry,
                &run_dir,
                observed,
                hermes_mode,
                publish_mode,
            )
        };
        let path = run_dir.join("review-schedule-item.json");
        write_json_file(&path, &report)?;
        reports.push(report);
    }
    let removed_run_dirs =
        apply_review_schedule_retention(&runs_dir, config.schedule.retention_run_count)?;
    let failed_count = reports
        .iter()
        .filter(|report| report.status == "failed")
        .count();
    let mode = if is_dry_run { "dry-run" } else { "execute" };
    let report_path = state_dir.join("review-schedule-report.json");
    let rollup_report_path = state_dir.join("review-schedule-rollup.json");
    let index_report_path = state_dir.join("review-schedule-index.json");
    let skipped_count = bounded_u32(skipped)?;
    let rollup_report =
        review_schedule_rollup_report(mode, &state_dir, &report_path, skipped_count, &reports)?;
    let report = ReviewScheduleReport {
        command: "review-schedule".to_owned(),
        mode: mode.to_owned(),
        state_dir: state_dir.display().to_string(),
        lock_path: lock_path.display().to_string(),
        run_count: bounded_u32(reports.len())?,
        planned_count: bounded_u32(
            reports
                .iter()
                .filter(|report| report.status == "planned")
                .count(),
        )?,
        failed_count: bounded_u32(failed_count)?,
        skipped_count,
        failure_code_counts: review_schedule_failure_code_counts(&reports)?,
        rollup_report_path: rollup_report_path.display().to_string(),
        index_report_path: index_report_path.display().to_string(),
        removed_run_dirs,
        runs: reports,
    };
    write_json_file(&report_path, &report)?;
    write_json_file(&rollup_report_path, &rollup_report)?;
    let index_report = review_schedule_index_report(
        &state_dir,
        &index_report_path,
        &report_path,
        &rollup_report_path,
        config.schedule.retention_run_count,
    )?;
    write_json_file(&index_report_path, &index_report)?;
    to_json(&report)
}

fn write_review_schedule_pre_run_failure_if_possible(
    args: &[String],
    error: &remora_core::Error,
) {
    let Ok(options) = parse_options(args) else {
        return;
    };
    let Ok(Some(state_dir)) = options.path_value("--state-dir") else {
        return;
    };
    if fs::create_dir_all(&state_dir).is_err() {
        return;
    }
    let report = review_schedule_pre_run_failure_report(&state_dir, error);
    let path = state_dir.join(REVIEW_SCHEDULE_PRE_RUN_FAILURE_FILE);
    let _ = write_json_file(&path, &report);
}

fn review_schedule_pre_run_failure_report(
    state_dir: &Path,
    error: &remora_core::Error,
) -> ReviewSchedulePreRunFailureReport {
    ReviewSchedulePreRunFailureReport {
        command: "review-schedule".to_owned(),
        status: "failed".to_owned(),
        health: "alert".to_owned(),
        state_dir: state_dir.display().to_string(),
        failure_code: review_schedule_pre_run_failure_code(error),
        error: error.to_string(),
    }
}

fn review_schedule_pre_run_failure_code(
    error: &remora_core::Error,
) -> ReviewScheduleFailureCode {
    match error {
        remora_core::Error::InvalidPolicy { field, reason } => {
            review_schedule_invalid_policy_failure_code(field, reason, false)
        }
        remora_core::Error::CapabilityMismatch { .. } => ReviewScheduleFailureCode::ConfigError,
        remora_core::Error::InvalidBound { .. }
        | remora_core::Error::BoundExceeded { .. } => ReviewScheduleFailureCode::ConfigError,
    }
}

fn run_review_schedule_status(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let state_dir = require_path(&options, "--state-dir")?;
    let format = options.string_value("--format").unwrap_or("json");
    let fail_on_selectors = review_schedule_fail_on_selectors_for_summary(&options)?;
    let operator_state_dir = options
        .path_value("--operator-state-dir")?
        .unwrap_or_else(|| state_dir.clone());
    let operator_status = operator_status_summary(&operator_state_dir)?;
    let status = match review_schedule_summary_report(&state_dir) {
        Ok(summary) => {
            review_schedule_status_report(&summary, &fail_on_selectors, operator_status.clone())?
        }
        Err(summary_error) => review_schedule_pre_run_failure_status_report(
            &state_dir,
            &fail_on_selectors,
            operator_status.clone(),
        )
        .or_else(|_pre_run_error| {
            review_schedule_operator_only_status_report(
                &state_dir,
                &fail_on_selectors,
                operator_status.clone(),
            )
        })
        .map_err(|_operator_only_error| summary_error)?,
    };
    fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "review_schedule.status.state_dir",
        reason: error.to_string(),
    })?;
    let last_status = review_schedule_last_status_report(&status, &fail_on_selectors)?;
    let last_status_path = state_dir.join(REVIEW_SCHEDULE_LAST_STATUS_FILE);
    write_json_file(&last_status_path, &last_status)?;
    enforce_review_schedule_status_fail_on(&status, &fail_on_selectors)?;
    match format {
        "json" => to_json(&status),
        "text" => Ok(review_schedule_status_text(&status)),
        _ => invalid_policy(
            "review_schedule.status.format",
            "format must be json or text",
        ),
    }
}

fn review_schedule_last_status_report(
    status: &ReviewScheduleStatusReport,
    selectors: &[ReviewScheduleFailOnSelector],
) -> Result<ReviewScheduleLastStatusReport> {
    let fail_on_selectors = review_schedule_fail_on_selector_names(selectors);
    let matched_selectors = review_schedule_status_matched_selector_names(status, selectors);
    Ok(ReviewScheduleLastStatusReport {
        command: "review-schedule last-status".to_owned(),
        state_dir: status.state_dir.clone(),
        health: status.health.clone(),
        alerting: status.alerting,
        mode: status.mode.clone(),
        fail_on_selector_count: bounded_u32(fail_on_selectors.len())?,
        matched_selector_count: bounded_u32(matched_selectors.len())?,
        fail_on_selectors,
        matched_selectors,
        run_count: status.run_count,
        failed_count: status.failed_count,
        pre_run_failure_count: status.pre_run_failure_count,
        failure_code_counts: status.failure_code_counts.clone(),
        reasoning_attempt_count: status.reasoning_attempt_count,
        reasoning_primary_attempt_count: status.reasoning_primary_attempt_count,
        reasoning_fallback_attempt_count: status.reasoning_fallback_attempt_count,
        reasoning_accepted_primary_count: status.reasoning_accepted_primary_count,
        reasoning_accepted_fallback_count: status.reasoning_accepted_fallback_count,
        reasoning_primary_profile_counts: status.reasoning_primary_profile_counts.clone(),
        reasoning_fallback_profile_counts: status.reasoning_fallback_profile_counts.clone(),
        reasoning_accepted_profile_counts: status.reasoning_accepted_profile_counts.clone(),
        reasoning_failed_attempt_profile_counts: status
            .reasoning_failed_attempt_profile_counts
            .clone(),
        latest_schedule_report_path: status.latest_schedule_report_path.clone(),
        latest_rollup_report_path: status.latest_rollup_report_path.clone(),
        operator_status: status.operator_status.clone(),
    })
}

fn review_schedule_fail_on_selector_names(
    selectors: &[ReviewScheduleFailOnSelector],
) -> Vec<String> {
    selectors
        .iter()
        .map(|selector| review_schedule_fail_on_selector_name(*selector).to_owned())
        .collect()
}

fn review_schedule_status_matched_selector_names(
    status: &ReviewScheduleStatusReport,
    selectors: &[ReviewScheduleFailOnSelector],
) -> Vec<String> {
    selectors
        .iter()
        .filter(|selector| review_schedule_status_selector_matches(status, **selector))
        .map(|selector| review_schedule_fail_on_selector_name(*selector).to_owned())
        .collect()
}

fn review_schedule_status_selector_matches(
    status: &ReviewScheduleStatusReport,
    selector: ReviewScheduleFailOnSelector,
) -> bool {
    match selector {
        ReviewScheduleFailOnSelector::Failed => status.failed_count > 0,
        ReviewScheduleFailOnSelector::PreRunFailure => status.pre_run_failure_count > 0,
        ReviewScheduleFailOnSelector::MissingReceipts => status.operator_status.missing_receipts,
        ReviewScheduleFailOnSelector::UnverifiedDelegatedWork => {
            status.operator_status.unverified_delegated_work
        }
        ReviewScheduleFailOnSelector::DirtyAfterMutation => {
            status.operator_status.dirty_after_mutation
        }
        ReviewScheduleFailOnSelector::BudgetExceededMutationAttempt => {
            status.operator_status.budget_exceeded_mutation_attempt
        }
        ReviewScheduleFailOnSelector::FailureCode(failure_code) => status
            .failure_code_counts
            .iter()
            .any(|count| count.failure_code == failure_code && count.count > 0),
    }
}

fn enforce_review_schedule_status_fail_on(
    status: &ReviewScheduleStatusReport,
    selectors: &[ReviewScheduleFailOnSelector],
) -> Result<()> {
    if status.alerting && !selectors.is_empty() {
        return invalid_policy(
            "review_schedule.status.fail_on",
            "review schedule status matched fail-on selector",
        );
    }
    Ok(())
}

fn review_schedule_status_report(
    summary: &ReviewScheduleSummaryReport,
    fail_on_selectors: &[ReviewScheduleFailOnSelector],
    operator_status: OperatorStatusSummary,
) -> Result<ReviewScheduleStatusReport> {
    let mut status = ReviewScheduleStatusReport {
        command: "review-schedule status".to_owned(),
        state_dir: summary.state_dir.clone(),
        health: String::new(),
        alerting: false,
        fail_on_selector_count: bounded_u32(fail_on_selectors.len())?,
        latest_schedule_report_path: summary.latest_schedule_report_path.clone(),
        latest_rollup_report_path: summary.latest_rollup_report_path.clone(),
        mode: summary.mode.clone(),
        run_count: summary.run_count,
        planned_count: summary.planned_count,
        ok_count: summary.ok_count,
        failed_count: summary.failed_count,
        skipped_count: summary.skipped_count,
        pre_run_failure_count: 0,
        failure_code_counts: summary.failure_code_counts.clone(),
        dashboard_count: summary.dashboard_count,
        finding_count: summary.finding_count,
        posted_comment_count: summary.posted_comment_count,
        total_anchor_count: summary.total_anchor_count,
        reasoning_attempt_count: summary.reasoning_attempt_count,
        reasoning_primary_attempt_count: summary.reasoning_primary_attempt_count,
        reasoning_fallback_attempt_count: summary.reasoning_fallback_attempt_count,
        reasoning_accepted_primary_count: summary.reasoning_accepted_primary_count,
        reasoning_accepted_fallback_count: summary.reasoning_accepted_fallback_count,
        reasoning_primary_profile_counts: summary.reasoning_primary_profile_counts.clone(),
        reasoning_fallback_profile_counts: summary.reasoning_fallback_profile_counts.clone(),
        reasoning_accepted_profile_counts: summary.reasoning_accepted_profile_counts.clone(),
        reasoning_failed_attempt_profile_counts: summary.reasoning_failed_attempt_profile_counts.clone(),
        operator_status,
    };
    status.alerting = fail_on_selectors
        .iter()
        .any(|selector| review_schedule_status_selector_matches(&status, *selector));
    status.health = review_schedule_status_health(summary, status.alerting);
    Ok(status)
}

fn review_schedule_status_health(summary: &ReviewScheduleSummaryReport, alerting: bool) -> String {
    if alerting {
        return "alert".to_owned();
    }
    if summary.failed_count > 0 || !summary.failure_code_counts.is_empty() {
        return "degraded".to_owned();
    }
    "ok".to_owned()
}

fn review_schedule_pre_run_failure_status_report(
    state_dir: &Path,
    fail_on_selectors: &[ReviewScheduleFailOnSelector],
    operator_status: OperatorStatusSummary,
) -> Result<ReviewScheduleStatusReport> {
    let path = state_dir.join(REVIEW_SCHEDULE_PRE_RUN_FAILURE_FILE);
    let failure: ReviewSchedulePreRunFailureReport = read_json_file(&path)?;
    let counts = vec![ReviewScheduleFailureCodeCount {
        failure_code: failure.failure_code,
        count: 1,
    }];
    let is_selected = fail_on_selectors.iter().any(|selector| match selector {
        ReviewScheduleFailOnSelector::Failed | ReviewScheduleFailOnSelector::PreRunFailure => true,
        ReviewScheduleFailOnSelector::MissingReceipts
        | ReviewScheduleFailOnSelector::UnverifiedDelegatedWork
        | ReviewScheduleFailOnSelector::DirtyAfterMutation
        | ReviewScheduleFailOnSelector::BudgetExceededMutationAttempt => false,
        ReviewScheduleFailOnSelector::FailureCode(code) => *code == failure.failure_code,
    });
    Ok(ReviewScheduleStatusReport {
        command: "review-schedule status".to_owned(),
        state_dir: failure.state_dir,
        health: "alert".to_owned(),
        alerting: is_selected || fail_on_selectors.is_empty(),
        fail_on_selector_count: bounded_u32(fail_on_selectors.len())?,
        latest_schedule_report_path: path.display().to_string(),
        latest_rollup_report_path: String::new(),
        mode: "pre-run-failure".to_owned(),
        run_count: 0,
        planned_count: 0,
        ok_count: 0,
        failed_count: 1,
        skipped_count: 0,
        pre_run_failure_count: 1,
        failure_code_counts: counts,
        dashboard_count: 0,
        finding_count: 0,
        posted_comment_count: 0,
        total_anchor_count: 0,
        reasoning_attempt_count: 0,
        reasoning_primary_attempt_count: 0,
        reasoning_fallback_attempt_count: 0,
        reasoning_accepted_primary_count: 0,
        reasoning_accepted_fallback_count: 0,
        reasoning_primary_profile_counts: Vec::new(),
        reasoning_fallback_profile_counts: Vec::new(),
        reasoning_accepted_profile_counts: Vec::new(),
        reasoning_failed_attempt_profile_counts: Vec::new(),
        operator_status,
    })
}

fn review_schedule_operator_only_status_report(
    state_dir: &Path,
    fail_on_selectors: &[ReviewScheduleFailOnSelector],
    operator_status: OperatorStatusSummary,
) -> Result<ReviewScheduleStatusReport> {
    let mut status = ReviewScheduleStatusReport {
        command: "review-schedule status".to_owned(),
        state_dir: state_dir.display().to_string(),
        health: String::new(),
        alerting: false,
        fail_on_selector_count: bounded_u32(fail_on_selectors.len())?,
        latest_schedule_report_path: String::new(),
        latest_rollup_report_path: String::new(),
        mode: "operator-only".to_owned(),
        run_count: 0,
        planned_count: 0,
        ok_count: 0,
        failed_count: 0,
        skipped_count: 0,
        pre_run_failure_count: 0,
        failure_code_counts: Vec::new(),
        dashboard_count: 0,
        finding_count: 0,
        posted_comment_count: 0,
        total_anchor_count: 0,
        reasoning_attempt_count: 0,
        reasoning_primary_attempt_count: 0,
        reasoning_fallback_attempt_count: 0,
        reasoning_accepted_primary_count: 0,
        reasoning_accepted_fallback_count: 0,
        reasoning_primary_profile_counts: Vec::new(),
        reasoning_fallback_profile_counts: Vec::new(),
        reasoning_accepted_profile_counts: Vec::new(),
        reasoning_failed_attempt_profile_counts: Vec::new(),
        operator_status,
    };
    status.alerting = fail_on_selectors
        .iter()
        .any(|selector| review_schedule_status_selector_matches(&status, *selector));
    status.health = review_schedule_operator_only_status_health(&status);
    Ok(status)
}

fn review_schedule_operator_only_status_health(status: &ReviewScheduleStatusReport) -> String {
    if status.alerting {
        return "alert".to_owned();
    }
    if status.operator_status.missing_receipts
        || status.operator_status.unverified_delegated_work
        || status.operator_status.dirty_after_mutation
        || status.operator_status.budget_exceeded_mutation_attempt
        || status.operator_status.verification_status != "success"
    {
        return "degraded".to_owned();
    }
    "ok".to_owned()
}

fn review_schedule_status_text(status: &ReviewScheduleStatusReport) -> String {
    format!(
        "review-schedule status: health={health} alerting={alerting} runs={runs} ok={ok} failed={failed} planned={planned} skipped={skipped} pre_run_failures={pre_run_failures} failure_codes={failure_codes} dashboards={dashboards} findings={findings} comments={comments} anchors={anchors} reasoning_attempts={reasoning_attempts} reasoning_primary_attempts={reasoning_primary_attempts} reasoning_fallback_attempts={reasoning_fallback_attempts} reasoning_accepted_primary={reasoning_accepted_primary} reasoning_accepted_fallback={reasoning_accepted_fallback} primary_profiles={primary_profiles} fallback_profiles={fallback_profiles} accepted_profiles={accepted_profiles} failed_attempt_profiles={failed_attempt_profiles} dirty_state={dirty_state} verification={verification} commit={commit} push={push} next_step={next_step} latest_rollup={rollup}\n",
        health = status.health,
        alerting = status.alerting,
        runs = status.run_count,
        ok = status.ok_count,
        failed = status.failed_count,
        planned = status.planned_count,
        skipped = status.skipped_count,
        pre_run_failures = status.pre_run_failure_count,
        failure_codes = status.failure_code_counts.len(),
        dashboards = status.dashboard_count,
        findings = status.finding_count,
        comments = status.posted_comment_count,
        anchors = status.total_anchor_count,
        reasoning_attempts = status.reasoning_attempt_count,
        reasoning_primary_attempts = status.reasoning_primary_attempt_count,
        reasoning_fallback_attempts = status.reasoning_fallback_attempt_count,
        reasoning_accepted_primary = status.reasoning_accepted_primary_count,
        reasoning_accepted_fallback = status.reasoning_accepted_fallback_count,
        primary_profiles = status.reasoning_primary_profile_counts.len(),
        fallback_profiles = status.reasoning_fallback_profile_counts.len(),
        accepted_profiles = status.reasoning_accepted_profile_counts.len(),
        failed_attempt_profiles = status.reasoning_failed_attempt_profile_counts.len(),
        dirty_state = status.operator_status.dirty_state,
        verification = status.operator_status.verification_status,
        commit = status.operator_status.commit_status,
        push = status.operator_status.push_status,
        next_step = status.operator_status.next_step,
        rollup = status.latest_rollup_report_path,
    )
}

fn run_review_schedule_summarize(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let state_dir = require_path(&options, "--state-dir")?;
    let format = options.string_value("--format").unwrap_or("json");
    let fail_on_selectors = review_schedule_fail_on_selectors_for_summary(&options)?;
    let summary = review_schedule_summary_report(&state_dir)?;
    enforce_review_schedule_fail_on_selectors(&summary, &fail_on_selectors)?;
    match format {
        "json" => to_json(&summary),
        "text" => Ok(review_schedule_summary_text(&summary)),
        _ => invalid_policy(
            "review_schedule.summarize.format",
            "format must be json or text",
        ),
    }
}

fn review_schedule_summary_report(state_dir: &Path) -> Result<ReviewScheduleSummaryReport> {
    let index_path = state_dir.join("review-schedule-index.json");
    let index: ReviewScheduleIndexReport = read_json_file(&index_path)?;
    let rollup_path = PathBuf::from(&index.latest_rollup_report_path);
    let rollup: ReviewScheduleRollupReport = read_json_file(&rollup_path)?;
    Ok(ReviewScheduleSummaryReport {
        command: "review-schedule summarize".to_owned(),
        state_dir: state_dir.display().to_string(),
        latest_schedule_report_path: index.latest_schedule_report_path,
        latest_rollup_report_path: index.latest_rollup_report_path,
        retained_rollup_count: bounded_u32(index.retained_rollups.len())?,
        mode: rollup.mode,
        run_count: rollup.run_count,
        planned_count: rollup.planned_count,
        ok_count: rollup.ok_count,
        failed_count: rollup.failed_count,
        skipped_count: rollup.skipped_count,
        failure_code_counts: rollup.failure_code_counts,
        dashboard_count: rollup.dashboard_count,
        finding_count: rollup.finding_count,
        effect_count: rollup.effect_count,
        escalation_note_count: rollup.escalation_note_count,
        escalation_reason_code_counts: rollup.escalation_reason_code_counts,
        total_anchor_count: rollup.total_anchor_count,
        left_anchor_count: rollup.left_anchor_count,
        right_anchor_count: rollup.right_anchor_count,
        files_with_anchors: rollup.files_with_anchors,
        posted_comment_count: rollup.posted_comment_count,
        routing_reason_code_counts: rollup.routing_reason_code_counts,
        reasoning_attempt_count: rollup.reasoning_attempt_count,
        reasoning_primary_attempt_count: rollup.reasoning_primary_attempt_count,
        reasoning_fallback_attempt_count: rollup.reasoning_fallback_attempt_count,
        reasoning_accepted_primary_count: rollup.reasoning_accepted_primary_count,
        reasoning_accepted_fallback_count: rollup.reasoning_accepted_fallback_count,
        reasoning_primary_profile_counts: rollup.reasoning_primary_profile_counts,
        reasoning_fallback_profile_counts: rollup.reasoning_fallback_profile_counts,
        reasoning_accepted_profile_counts: rollup.reasoning_accepted_profile_counts,
        reasoning_failed_attempt_profile_counts: rollup.reasoning_failed_attempt_profile_counts,
    })
}

fn review_schedule_summary_text(summary: &ReviewScheduleSummaryReport) -> String {
    format!(
        "review-schedule {mode}: runs={runs} ok={ok} failed={failed} planned={planned} skipped={skipped} failure_codes={failure_codes} dashboards={dashboards} findings={findings} escalations={escalations} comments={comments} anchors={anchors} reasoning_attempts={reasoning_attempts} reasoning_primary_attempts={reasoning_primary_attempts} reasoning_fallback_attempts={reasoning_fallback_attempts} reasoning_accepted_primary={reasoning_accepted_primary} reasoning_accepted_fallback={reasoning_accepted_fallback} primary_profiles={primary_profiles} fallback_profiles={fallback_profiles} accepted_profiles={accepted_profiles} failed_attempt_profiles={failed_attempt_profiles} latest_rollup={rollup}\n",
        mode = summary.mode,
        runs = summary.run_count,
        ok = summary.ok_count,
        failed = summary.failed_count,
        planned = summary.planned_count,
        skipped = summary.skipped_count,
        failure_codes = summary.failure_code_counts.len(),
        dashboards = summary.dashboard_count,
        findings = summary.finding_count,
        escalations = summary.escalation_note_count,
        comments = summary.posted_comment_count,
        anchors = summary.total_anchor_count,
        reasoning_attempts = summary.reasoning_attempt_count,
        reasoning_primary_attempts = summary.reasoning_primary_attempt_count,
        reasoning_fallback_attempts = summary.reasoning_fallback_attempt_count,
        reasoning_accepted_primary = summary.reasoning_accepted_primary_count,
        reasoning_accepted_fallback = summary.reasoning_accepted_fallback_count,
        primary_profiles = summary.reasoning_primary_profile_counts.len(),
        fallback_profiles = summary.reasoning_fallback_profile_counts.len(),
        accepted_profiles = summary.reasoning_accepted_profile_counts.len(),
        failed_attempt_profiles = summary.reasoning_failed_attempt_profile_counts.len(),
        rollup = summary.latest_rollup_report_path,
    )
}

fn operator_status_summary(state_dir: &Path) -> Result<OperatorStatusSummary> {
    let stint_path = state_dir.join(OPERATOR_STINT_FILE);
    if !stint_path.exists() {
        return Ok(OperatorStatusSummary {
            active_openspec_queue: Vec::new(),
            dirty_state: "unknown".to_owned(),
            verification_status: "missing".to_owned(),
            commit_status: "missing".to_owned(),
            push_status: "missing".to_owned(),
            missing_receipts: true,
            unverified_delegated_work: false,
            dirty_after_mutation: false,
            budget_exceeded_mutation_attempt: false,
            next_step:
                "write operator stint receipts because status has no persisted operator-stint.json"
                    .to_owned(),
        });
    }
    let stint: OperatorStint = read_json_file(&stint_path)?;
    stint.validate(OperatorBounds::conservative_default())?;
    let active_openspec_queue = stint
        .repository
        .active_openspec_changes
        .iter()
        .map(|change| {
            format!(
                "{}:{}/{}",
                change.name,
                change.done_tasks,
                change.total_tasks()
            )
        })
        .collect();
    let verification_success = stint.receipts.iter().any(|receipt| {
        receipt.kind == SideEffectKind::Verification && receipt.status == ReceiptStatus::Success
    });
    let mut mutation_attempted = stint.receipts.iter().any(|receipt| {
        matches!(
            receipt.kind,
            SideEffectKind::ArtifactWrite
                | SideEffectKind::GitCommit
                | SideEffectKind::GitPush
                | SideEffectKind::ForgePublication
        )
    });
    if stint.verified_commit.is_some() {
        mutation_attempted = true;
    }
    let unverified_delegated_work = stint.delegation_receipts.iter().any(|receipt| {
        receipt.declared_receipt.status == ReceiptStatus::Success
            && receipt.parent_verification != ParentVerificationStatus::Verified
    });
    let budget_exceeded_mutation_attempt =
        mutation_attempted && stint.budget.decision == BudgetDecision::Blocked;
    let missing_receipts = stint.receipts.is_empty() && stint.delegation_receipts.is_empty();
    let dirty_after_mutation =
        mutation_attempted && stint.repository.dirty_state == DirtyState::Dirty;
    let commit_status = stint
        .verified_commit
        .as_ref()
        .map_or(ReceiptStatus::Pending, |receipt| receipt.status);
    let push_status = if stint
        .verified_commit
        .as_ref()
        .is_some_and(|receipt| receipt.pushed_remote.is_some() && receipt.pushed_ref.is_some())
    {
        ReceiptStatus::Success
    } else {
        ReceiptStatus::Pending
    };
    let next_step = if missing_receipts {
        "write verification receipts because no side-effect receipts were persisted"
    } else if unverified_delegated_work {
        "verify delegated work in the parent run because worker success is not parent-checked"
    } else if dirty_after_mutation {
        "clean or commit the worktree because mutation left dirty state"
    } else if budget_exceeded_mutation_attempt {
        "checkpoint before more mutation because budget policy is blocked"
    } else if !verification_success {
        "run verification because no successful verification receipt exists"
    } else if stint.repository.active_openspec_changes.is_empty() {
        "select the next OpenSpec change because operator receipts are healthy and no active queue exists"
    } else {
        "continue the active OpenSpec queue because operator receipts are healthy"
    };
    Ok(OperatorStatusSummary {
        active_openspec_queue,
        dirty_state: dirty_state_name(stint.repository.dirty_state).to_owned(),
        verification_status: if verification_success {
            "success"
        } else {
            "pending"
        }
        .to_owned(),
        commit_status: receipt_status_name(commit_status).to_owned(),
        push_status: receipt_status_name(push_status).to_owned(),
        missing_receipts,
        unverified_delegated_work,
        dirty_after_mutation,
        budget_exceeded_mutation_attempt,
        next_step: next_step.to_owned(),
    })
}

fn dirty_state_name(state: DirtyState) -> &'static str {
    match state {
        DirtyState::Clean => "clean",
        DirtyState::Dirty => "dirty",
        DirtyState::Unknown => "unknown",
    }
}

fn receipt_status_name(status: ReceiptStatus) -> &'static str {
    match status {
        ReceiptStatus::Pending => "pending",
        ReceiptStatus::Success => "success",
        ReceiptStatus::Failed => "failed",
    }
}

fn review_schedule_fail_on_selectors_for_summary(
    options: &ParsedOptions<'_>,
) -> Result<Vec<ReviewScheduleFailOnSelector>> {
    let cli_selectors = parse_review_schedule_fail_on_selectors(options)?;
    if !cli_selectors.is_empty() || options.has_pair("--fail-on") {
        return Ok(cli_selectors);
    }
    let Some(config_path) = options.path_value("--config")? else {
        return Ok(Vec::new());
    };
    let config: OperatorConfig = read_json_file(&config_path)?;
    validate_operator_config(&config)?;
    configured_review_schedule_fail_on_selectors(&config)
}

fn configured_review_schedule_fail_on_selectors(
    config: &OperatorConfig,
) -> Result<Vec<ReviewScheduleFailOnSelector>> {
    let mut selectors = Vec::new();
    for raw_selector in &config.schedule.summary_fail_on {
        push_review_schedule_fail_on_selector(
            &mut selectors,
            "schedule.summary_fail_on",
            raw_selector,
        )?;
    }
    for repository in &config.schedule.repositories {
        for raw_selector in &repository.summary_fail_on {
            push_review_schedule_fail_on_selector(
                &mut selectors,
                "schedule.repositories.summary_fail_on",
                raw_selector,
            )?;
        }
    }
    Ok(selectors)
}

fn parse_review_schedule_fail_on_selectors(
    options: &ParsedOptions<'_>,
) -> Result<Vec<ReviewScheduleFailOnSelector>> {
    let Some(raw_selectors) = options.string_value("--fail-on") else {
        return Ok(Vec::new());
    };
    if raw_selectors.is_empty() {
        return invalid_policy(
            "review_schedule.summarize.fail_on",
            "fail-on selector must not be empty",
        );
    }
    let mut selectors = Vec::new();
    for raw_selector in raw_selectors.split(',') {
        push_review_schedule_fail_on_selector(
            &mut selectors,
            "review_schedule.summarize.fail_on",
            raw_selector,
        )?;
    }
    Ok(selectors)
}

fn push_review_schedule_fail_on_selector(
    selectors: &mut Vec<ReviewScheduleFailOnSelector>,
    field: &'static str,
    raw_selector: &str,
) -> Result<()> {
    let selector = parse_review_schedule_fail_on_selector(raw_selector, field)?;
    if !selectors.contains(&selector) {
        selectors.push(selector);
    }
    if selectors.len() > MAX_REVIEW_SCHEDULE_FAIL_ON_SELECTORS {
        return Err(remora_core::Error::BoundExceeded {
            field: "review_schedule.summarize.fail_on_count",
            actual: bounded_u32(selectors.len())?,
            max: bounded_u32(MAX_REVIEW_SCHEDULE_FAIL_ON_SELECTORS)?,
        });
    }
    Ok(())
}

fn parse_review_schedule_fail_on_selector(
    raw_selector: &str,
    field: &'static str,
) -> Result<ReviewScheduleFailOnSelector> {
    match raw_selector {
        "failed" => Ok(ReviewScheduleFailOnSelector::Failed),
        "pre_run_failure" => Ok(ReviewScheduleFailOnSelector::PreRunFailure),
        "missing_receipts" => Ok(ReviewScheduleFailOnSelector::MissingReceipts),
        "unverified_delegated_work" => Ok(ReviewScheduleFailOnSelector::UnverifiedDelegatedWork),
        "dirty_after_mutation" => Ok(ReviewScheduleFailOnSelector::DirtyAfterMutation),
        "budget_exceeded_mutation_attempt" | "budget_exceeded_mutation_attempts" => {
            Ok(ReviewScheduleFailOnSelector::BudgetExceededMutationAttempt)
        }
        "config_error" => Ok(ReviewScheduleFailOnSelector::FailureCode(
            ReviewScheduleFailureCode::ConfigError,
        )),
        "lock_contention" => Ok(ReviewScheduleFailOnSelector::FailureCode(
            ReviewScheduleFailureCode::LockContention,
        )),
        "provider_failure" => Ok(ReviewScheduleFailOnSelector::FailureCode(
            ReviewScheduleFailureCode::ProviderFailure,
        )),
        "child_review_failure" => Ok(ReviewScheduleFailOnSelector::FailureCode(
            ReviewScheduleFailureCode::ChildReviewFailure,
        )),
        "other" => Ok(ReviewScheduleFailOnSelector::FailureCode(
            ReviewScheduleFailureCode::Other,
        )),
        _ => invalid_policy(
            field,
            format!("unsupported fail-on selector `{raw_selector}`"),
        ),
    }
}

fn enforce_review_schedule_fail_on_selectors(
    summary: &ReviewScheduleSummaryReport,
    selectors: &[ReviewScheduleFailOnSelector],
) -> Result<()> {
    for selector in selectors {
        if review_schedule_fail_on_selector_matches(summary, *selector) {
            return invalid_policy(
                "review_schedule.summarize.fail_on",
                format!(
                    "review schedule summary matched fail-on selector `{}`",
                    review_schedule_fail_on_selector_name(*selector)
                ),
            );
        }
    }
    Ok(())
}

fn review_schedule_fail_on_selector_matches(
    summary: &ReviewScheduleSummaryReport,
    selector: ReviewScheduleFailOnSelector,
) -> bool {
    match selector {
        ReviewScheduleFailOnSelector::Failed => summary.failed_count > 0,
        ReviewScheduleFailOnSelector::PreRunFailure
        | ReviewScheduleFailOnSelector::MissingReceipts
        | ReviewScheduleFailOnSelector::UnverifiedDelegatedWork
        | ReviewScheduleFailOnSelector::DirtyAfterMutation
        | ReviewScheduleFailOnSelector::BudgetExceededMutationAttempt => false,
        ReviewScheduleFailOnSelector::FailureCode(failure_code) => summary
            .failure_code_counts
            .iter()
            .any(|count| count.failure_code == failure_code && count.count > 0),
    }
}

fn review_schedule_fail_on_selector_name(selector: ReviewScheduleFailOnSelector) -> &'static str {
    match selector {
        ReviewScheduleFailOnSelector::Failed => "failed",
        ReviewScheduleFailOnSelector::PreRunFailure => "pre_run_failure",
        ReviewScheduleFailOnSelector::MissingReceipts => "missing_receipts",
        ReviewScheduleFailOnSelector::UnverifiedDelegatedWork => "unverified_delegated_work",
        ReviewScheduleFailOnSelector::DirtyAfterMutation => "dirty_after_mutation",
        ReviewScheduleFailOnSelector::BudgetExceededMutationAttempt => {
            "budget_exceeded_mutation_attempt"
        }
        ReviewScheduleFailOnSelector::FailureCode(failure_code) => {
            review_schedule_failure_code_name(failure_code)
        }
    }
}

fn review_schedule_failure_code_name(failure_code: ReviewScheduleFailureCode) -> &'static str {
    match failure_code {
        ReviewScheduleFailureCode::ConfigError => "config_error",
        ReviewScheduleFailureCode::LockContention => "lock_contention",
        ReviewScheduleFailureCode::ProviderFailure => "provider_failure",
        ReviewScheduleFailureCode::ChildReviewFailure => "child_review_failure",
        ReviewScheduleFailureCode::Other => "other",
    }
}

struct ReviewScheduleLock {
    path: PathBuf,
}

impl ReviewScheduleLock {
    fn acquire(path: &Path) -> Result<Self> {
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(_file) => {
                fs::write(path, format!("pid={}\n", std::process::id())).map_err(|error| {
                    remora_core::Error::InvalidPolicy {
                        field: "review_schedule.lock",
                        reason: error.to_string(),
                    }
                })?;
                Ok(Self {
                    path: path.to_path_buf(),
                })
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => invalid_policy(
                "review_schedule.lock",
                "another scheduled review run is already active",
            ),
            Err(error) => Err(remora_core::Error::InvalidPolicy {
                field: "review_schedule.lock",
                reason: error.to_string(),
            }),
        }
    }
}

impl Drop for ReviewScheduleLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[derive(Debug, Clone)]
struct ScheduledReviewEntry<'a> {
    repository: &'a ScheduledReviewRepository,
    provider_config: &'a ForgejoPublicationConfig,
    change_request_id: String,
}

fn scheduled_review_entries(
    config: &OperatorConfig,
    include_discovery: bool,
) -> Result<Vec<ScheduledReviewEntry<'_>>> {
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();
    for repository in &config.schedule.repositories {
        let provider_config = scheduled_provider_config(repository)?;
        for change_request_id in &repository.change_requests {
            validate_non_empty_cli("schedule.change_requests", change_request_id)?;
            push_scheduled_review_entry(
                config,
                repository,
                provider_config,
                change_request_id.clone(),
                &mut entries,
                &mut seen,
            )?;
        }
        if include_discovery && repository.discover_open_change_requests {
            for change_request_id in
                discover_scheduled_change_request_ids(config, repository, provider_config)?
            {
                push_scheduled_review_entry(
                    config,
                    repository,
                    provider_config,
                    change_request_id,
                    &mut entries,
                    &mut seen,
                )?;
            }
        }
    }
    Ok(entries)
}

fn push_scheduled_review_entry<'a>(
    config: &OperatorConfig,
    repository: &'a ScheduledReviewRepository,
    provider_config: &'a ForgejoPublicationConfig,
    change_request_id: String,
    entries: &mut Vec<ScheduledReviewEntry<'a>>,
    seen: &mut BTreeSet<String>,
) -> Result<()> {
    validate_non_empty_cli("schedule.change_requests", &change_request_id)?;
    let key = format!(
        "{:?}:{}/{}:{}",
        repository.provider, provider_config.owner, provider_config.repository, change_request_id
    );
    if !seen.insert(key) {
        return Ok(());
    }
    if entries.len() >= config.bounds.max_queued_change_requests as usize {
        return Err(remora_core::Error::BoundExceeded {
            field: "schedule.change_requests",
            actual: bounded_u32(entries.len().saturating_add(1))?,
            max: config.bounds.max_queued_change_requests,
        });
    }
    entries.push(ScheduledReviewEntry {
        repository,
        provider_config,
        change_request_id,
    });
    Ok(())
}

fn discover_scheduled_change_request_ids(
    config: &OperatorConfig,
    repository: &ScheduledReviewRepository,
    provider_config: &ForgejoPublicationConfig,
) -> Result<Vec<String>> {
    let base_branch = repository
        .discovery_base_branch
        .as_deref()
        .unwrap_or(provider_config.base_branch.as_str());
    let limit = repository.discovery_limit;
    match repository.provider {
        ProviderKind::Forgejo | ProviderKind::Gitea => {
            let adapter_config = forgejo_adapter_config(provider_config, config.forge_capabilities);
            let transport = UreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = ForgejoForgeClient::new(adapter_config, transport);
            client.list_open_change_request_ids(base_branch, limit, config.bounds)
        }
        ProviderKind::GitHub => {
            let adapter_config = github_adapter_config(provider_config, config.forge_capabilities);
            let transport = GithubUreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = GithubForgeClient::new(adapter_config, transport);
            client.list_open_change_request_ids(base_branch, limit, config.bounds)
        }
        ProviderKind::GitLab => {
            let adapter_config = gitlab_adapter_config(provider_config, config.forge_capabilities);
            let transport = GitlabUreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = GitlabForgeClient::new(adapter_config, transport);
            client.list_open_change_request_ids(base_branch, limit, config.bounds)
        }
        ProviderKind::PlainGit => missing_forge_capability("schedule.discovery"),
    }
}

fn scheduled_provider_config(
    repository: &ScheduledReviewRepository,
) -> Result<&ForgejoPublicationConfig> {
    match repository.provider {
        ProviderKind::Forgejo | ProviderKind::Gitea => {
            repository
                .forgejo
                .as_ref()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "schedule.repositories.forgejo",
                    reason: "scheduled Forgejo/Gitea repository requires explicit configuration"
                        .to_owned(),
                })
        }
        ProviderKind::GitHub => {
            repository
                .github
                .as_ref()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "schedule.repositories.github",
                    reason: "scheduled GitHub repository requires explicit configuration"
                        .to_owned(),
                })
        }
        ProviderKind::GitLab => {
            repository
                .gitlab
                .as_ref()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "schedule.repositories.gitlab",
                    reason: "scheduled GitLab repository requires explicit configuration"
                        .to_owned(),
                })
        }
        ProviderKind::PlainGit => missing_forge_capability("schedule.repositories.plain_git"),
    }
}

fn scheduled_repository_ref(entry: &ScheduledReviewEntry<'_>) -> RepositoryRef {
    RepositoryRef {
        forge: forge_kind_for_provider(entry.repository.provider),
        owner: entry.provider_config.owner.clone(),
        name: entry.provider_config.repository.clone(),
        default_branch: BranchName {
            value: entry.provider_config.base_branch.clone(),
        },
    }
}

fn run_scheduled_review_entry(
    base_config: &OperatorConfig,
    entry: &ScheduledReviewEntry<'_>,
    run_dir: &Path,
    observed_at_unix_ms: u64,
    hermes_mode: Option<ReasoningStageMode>,
    publish_mode: Option<PublishStageMode>,
) -> ReviewScheduleRunReport {
    let mut item_config = base_config.clone();
    item_config.publication = ProviderPublicationPolicy {
        enabled: true,
        provider: Some(entry.repository.provider),
        forgejo: match entry.repository.provider {
            ProviderKind::Forgejo | ProviderKind::Gitea => Some(entry.provider_config.clone()),
            ProviderKind::GitHub | ProviderKind::GitLab | ProviderKind::PlainGit => None,
        },
        github: match entry.repository.provider {
            ProviderKind::GitHub => Some(entry.provider_config.clone()),
            ProviderKind::Forgejo | ProviderKind::Gitea | ProviderKind::GitLab | ProviderKind::PlainGit => None,
        },
        gitlab: match entry.repository.provider {
            ProviderKind::GitLab => Some(entry.provider_config.clone()),
            ProviderKind::Forgejo | ProviderKind::Gitea | ProviderKind::GitHub | ProviderKind::PlainGit => None,
        },
    };
    if let Ok(reasoning) = selected_repository_reasoning_policy(base_config, entry.repository) {
        item_config.reasoning = reasoning.clone();
    }
    let reasoning_cli = scheduled_reasoning_cli_name(base_config, entry)
        .unwrap_or_else(|error| format!("invalid: {error}"));
    let reasoning_primary_profile = scheduled_reasoning_primary_profile(base_config, entry).unwrap_or(None);
    let reasoning_model = scheduled_reasoning_model(base_config, entry).unwrap_or(None);
    let reasoning_provider = scheduled_reasoning_provider(base_config, entry).unwrap_or(None);
    let reasoning_fallbacks = scheduled_reasoning_fallbacks(base_config, entry).unwrap_or_default();
    let result = run_review_orchestration_from_input(
        &item_config,
        "schedule-provider-fetch",
        run_dir,
        fetch_review_input_from_provider(
            &item_config,
            &entry.change_request_id,
            observed_at_unix_ms,
        ),
        hermes_mode,
        publish_mode,
    );
    match result {
        Ok(report) => {
            let reasoning_report_path = report.hermes_report_path.clone();
            let (reasoning_attempts, reasoning_accepted_attempt_index) = reasoning_report_path
                .as_deref()
                .and_then(|path| review_schedule_reasoning_projection(path).ok())
                .unwrap_or_default();
            let reasoning_attempt_count = bounded_u32(reasoning_attempts.len()).unwrap_or(0);
            let reasoning_primary_attempt_count =
                bounded_u32(reasoning_primary_attempt_count(&reasoning_attempts)).unwrap_or(0);
            let reasoning_fallback_attempt_count =
                bounded_u32(reasoning_fallback_attempt_count(&reasoning_attempts)).unwrap_or(0);
            let reasoning_accepted_primary =
                reasoning_accepted_primary(&reasoning_attempts, reasoning_accepted_attempt_index);
            let reasoning_accepted_fallback =
                reasoning_accepted_fallback(&reasoning_attempts, reasoning_accepted_attempt_index);
            ReviewScheduleRunReport {
                provider: entry.repository.provider,
                repository: scheduled_repository_ref(entry),
                change_request_id: entry.change_request_id.clone(),
                reasoning_cli,
                reasoning_primary_profile: reasoning_primary_profile.clone(),
                reasoning_model: reasoning_model.clone(),
                reasoning_provider: reasoning_provider.clone(),
                reasoning_fallbacks: reasoning_fallbacks.clone(),
                reasoning_report_path,
                reasoning_attempts,
                reasoning_attempt_count,
                reasoning_primary_attempt_count,
                reasoning_fallback_attempt_count,
                reasoning_accepted_attempt_index,
                reasoning_accepted_primary,
                reasoning_accepted_fallback,
                state_dir: run_dir.display().to_string(),
                status: "ok".to_owned(),
                failure_code: None,
                review_report_path: Some(report.review_report_path),
                review_dashboard_path: Some(report.review_dashboard_path),
                error: None,
            }
        }
        Err(error) => {
            let reasoning_report_path = failed_review_reasoning_report_path(run_dir);
            let (reasoning_attempts, reasoning_accepted_attempt_index) = reasoning_report_path
                .as_deref()
                .and_then(|path| review_schedule_reasoning_projection(path).ok())
                .unwrap_or_default();
            let reasoning_attempt_count = bounded_u32(reasoning_attempts.len()).unwrap_or(0);
            let reasoning_primary_attempt_count =
                bounded_u32(reasoning_primary_attempt_count(&reasoning_attempts)).unwrap_or(0);
            let reasoning_fallback_attempt_count =
                bounded_u32(reasoning_fallback_attempt_count(&reasoning_attempts)).unwrap_or(0);
            let reasoning_accepted_primary =
                reasoning_accepted_primary(&reasoning_attempts, reasoning_accepted_attempt_index);
            let reasoning_accepted_fallback =
                reasoning_accepted_fallback(&reasoning_attempts, reasoning_accepted_attempt_index);
            ReviewScheduleRunReport {
                provider: entry.repository.provider,
                repository: scheduled_repository_ref(entry),
                change_request_id: entry.change_request_id.clone(),
                reasoning_cli,
                reasoning_primary_profile: reasoning_primary_profile.clone(),
                reasoning_model: reasoning_model.clone(),
                reasoning_provider: reasoning_provider.clone(),
                reasoning_fallbacks: reasoning_fallbacks.clone(),
                reasoning_report_path,
                reasoning_attempts,
                reasoning_attempt_count,
                reasoning_primary_attempt_count,
                reasoning_fallback_attempt_count,
                reasoning_accepted_attempt_index,
                reasoning_accepted_primary,
                reasoning_accepted_fallback,
                state_dir: run_dir.display().to_string(),
                status: "failed".to_owned(),
                failure_code: Some(review_schedule_child_failure_code(&error)),
                review_report_path: None,
                review_dashboard_path: None,
                error: Some(error.to_string()),
            }
        }
    }
}

fn review_schedule_reasoning_projection(
    hermes_report_path: &str,
) -> Result<(Vec<ReasoningAttemptEvidence>, Option<u32>)> {
    let path = PathBuf::from(hermes_report_path);
    let report: ReasoningStageReport = read_json_file(&path)?;
    Ok(reasoning_attempt_projection_from_stage_report(&report))
}

fn failed_review_reasoning_report_path(run_dir: &Path) -> Option<String> {
    let path = run_dir.join("review-hermes-report.json");
    path.exists().then(|| path.display().to_string())
}

fn fail_closed_on_reasoning_stage_failure(report: &ReasoningStageReport) -> Result<()> {
    if let Some(request) = report
        .reports
        .iter()
        .find(|request| request.status.starts_with("failed:"))
    {
        return invalid_policy("reasoning_cli.failure", request.status.clone());
    }
    Ok(())
}

fn reasoning_attempt_projection_from_stage_report(
    report: &ReasoningStageReport,
) -> (Vec<ReasoningAttemptEvidence>, Option<u32>) {
    let mut attempts = Vec::new();
    let mut accepted_attempt_index = None;
    for request in &report.reports {
        let offset = attempts.len();
        if accepted_attempt_index.is_none() {
            accepted_attempt_index = request
                .accepted_attempt_index
                .and_then(|index| u32::try_from(offset).ok().and_then(|base| base.checked_add(index)));
        }
        attempts.extend(request.attempts.clone());
    }
    (attempts, accepted_attempt_index)
}
fn reasoning_primary_attempt_count(attempts: &[ReasoningAttemptEvidence]) -> usize {
    attempts
        .iter()
        .filter(|attempt| attempt.role == "primary")
        .count()
}

fn reasoning_fallback_attempt_count(attempts: &[ReasoningAttemptEvidence]) -> usize {
    attempts
        .iter()
        .filter(|attempt| attempt.role == "fallback")
        .count()
}

fn accepted_reasoning_attempt(
    attempts: &[ReasoningAttemptEvidence],
    accepted_attempt_index: Option<u32>,
) -> Option<&ReasoningAttemptEvidence> {
    accepted_attempt_index.and_then(|index| attempts.get(usize::try_from(index).ok()?))
}

fn reasoning_accepted_primary(
    attempts: &[ReasoningAttemptEvidence],
    accepted_attempt_index: Option<u32>,
) -> bool {
    accepted_reasoning_attempt(attempts, accepted_attempt_index)
        .map(|attempt| attempt.role == "primary")
        .unwrap_or(false)
}

fn reasoning_accepted_fallback(
    attempts: &[ReasoningAttemptEvidence],
    accepted_attempt_index: Option<u32>,
) -> bool {
    accepted_reasoning_attempt(attempts, accepted_attempt_index)
        .map(|attempt| attempt.role == "fallback")
        .unwrap_or(false)
}

fn add_reasoning_profile_count(
    counts: &mut Vec<ReasoningProfileCount>,
    profile: &str,
) -> Result<()> {
    if let Some(existing) = counts.iter_mut().find(|count| count.profile == profile) {
        existing.count = checked_add_u32(existing.count, 1)?;
        return Ok(());
    }
    counts.push(ReasoningProfileCount {
        profile: profile.to_owned(),
        count: 1,
    });
    counts.sort_by(|left, right| left.profile.cmp(&right.profile));
    Ok(())
}

fn reasoning_profile_label(profile: Option<&str>) -> &str {
    profile.filter(|value| !value.is_empty()).unwrap_or("inline")
}

fn add_review_schedule_reasoning_to_rollup(
    rollup: &mut ReviewScheduleRollupReport,
    run: &ReviewScheduleRunReport,
) -> Result<()> {
    rollup.reasoning_attempt_count = checked_add_u32(
        rollup.reasoning_attempt_count,
        bounded_u32(run.reasoning_attempts.len())?,
    )?;
    rollup.reasoning_primary_attempt_count = checked_add_u32(
        rollup.reasoning_primary_attempt_count,
        bounded_u32(reasoning_primary_attempt_count(&run.reasoning_attempts))?,
    )?;
    rollup.reasoning_fallback_attempt_count = checked_add_u32(
        rollup.reasoning_fallback_attempt_count,
        bounded_u32(reasoning_fallback_attempt_count(&run.reasoning_attempts))?,
    )?;
    if let Some(profile) = run.reasoning_primary_profile.as_deref() {
        add_reasoning_profile_count(&mut rollup.reasoning_primary_profile_counts, profile)?;
    } else {
        add_reasoning_profile_count(&mut rollup.reasoning_primary_profile_counts, "inline")?;
    }
    for profile in &run.reasoning_fallbacks {
        add_reasoning_profile_count(&mut rollup.reasoning_fallback_profile_counts, profile)?;
    }
    if let Some(accepted_index) = run.reasoning_accepted_attempt_index
        && let Some(attempt) = usize::try_from(accepted_index)
            .ok()
            .and_then(|index| run.reasoning_attempts.get(index))
    {
        add_reasoning_profile_count(
            &mut rollup.reasoning_accepted_profile_counts,
            reasoning_profile_label(attempt.profile.as_deref()),
        )?;
    }
    for attempt in run
        .reasoning_attempts
        .iter()
        .filter(|attempt| attempt.status != "accepted")
    {
        add_reasoning_profile_count(
            &mut rollup.reasoning_failed_attempt_profile_counts,
            reasoning_profile_label(attempt.profile.as_deref()),
        )?;
    }
    if reasoning_accepted_primary(&run.reasoning_attempts, run.reasoning_accepted_attempt_index) {
        rollup.reasoning_accepted_primary_count =
            checked_add_u32(rollup.reasoning_accepted_primary_count, 1)?;
    }
    if reasoning_accepted_fallback(&run.reasoning_attempts, run.reasoning_accepted_attempt_index) {
        rollup.reasoning_accepted_fallback_count =
            checked_add_u32(rollup.reasoning_accepted_fallback_count, 1)?;
    }
    Ok(())
}

fn review_dashboard_report(
    review_report_path: &Path,
    inline_anchor_coverage_path: &Path,
    publish_report_path: Option<&str>,
    review_report: &ReviewRunReport,
    coverage_report: &InlineAnchorCoverageReport,
) -> ReviewDashboardReport {
    let publication_report = review_report.publication_report.as_ref();
    let (reasoning_attempts, reasoning_accepted_attempt_index) = review_report
        .hermes_report
        .as_ref()
        .map(reasoning_attempt_projection_from_stage_report)
        .unwrap_or_default();
    let reasoning_attempt_count = bounded_u32(reasoning_attempts.len()).unwrap_or(0);
    let reasoning_fallback_attempt_count = bounded_u32(reasoning_fallback_attempt_count(&reasoning_attempts)).unwrap_or(0);
    let reasoning_accepted_fallback = reasoning_accepted_attempt_index
        .and_then(|index| reasoning_attempts.get(usize::try_from(index).ok()?))
        .map(|attempt| attempt.role == "fallback")
        .unwrap_or(false);
    ReviewDashboardReport {
        command: "review-dashboard".to_owned(),
        repository: review_report.repository.clone(),
        change_request_id: review_report.change_request_id.clone(),
        review_report_path: review_report_path.display().to_string(),
        inline_anchor_coverage_path: inline_anchor_coverage_path.display().to_string(),
        publish_report_path: publish_report_path.map(str::to_owned),
        finding_count: review_report.finding_count,
        effect_count: review_report.effect_count,
        escalation_note_count: review_report.escalation_note_count,
        escalation_reason_code_counts: review_report.escalation_reason_code_counts.clone(),
        total_anchor_count: coverage_report.total_anchor_count,
        left_anchor_count: coverage_report.left_anchor_count,
        right_anchor_count: coverage_report.right_anchor_count,
        files_with_anchors: coverage_report.files_with_anchors,
        posted_comment_count: publication_report
            .map(|report| report.posted_comment_count)
            .unwrap_or(0),
        routing_reason_code_counts: publication_report
            .map(|report| report.routing_reason_code_counts.clone())
            .unwrap_or_default(),
        reasoning_attempt_count,
        reasoning_fallback_attempt_count,
        reasoning_accepted_attempt_index,
        reasoning_accepted_fallback,
        reasoning_attempts,
    }
}

fn review_schedule_rollup_report(
    mode: &str,
    state_dir: &Path,
    schedule_report_path: &Path,
    skipped_count: u32,
    runs: &[ReviewScheduleRunReport],
) -> Result<ReviewScheduleRollupReport> {
    let mut rollup = ReviewScheduleRollupReport {
        command: "review-schedule-rollup".to_owned(),
        mode: mode.to_owned(),
        state_dir: state_dir.display().to_string(),
        schedule_report_path: schedule_report_path.display().to_string(),
        run_count: bounded_u32(runs.len())?,
        planned_count: 0,
        ok_count: 0,
        failed_count: 0,
        skipped_count,
        failure_code_counts: Vec::new(),
        dashboard_count: 0,
        finding_count: 0,
        effect_count: 0,
        escalation_note_count: 0,
        escalation_reason_code_counts: Vec::new(),
        total_anchor_count: 0,
        left_anchor_count: 0,
        right_anchor_count: 0,
        files_with_anchors: 0,
        posted_comment_count: 0,
        routing_reason_code_counts: Vec::new(),
        reasoning_attempt_count: 0,
        reasoning_primary_attempt_count: 0,
        reasoning_fallback_attempt_count: 0,
        reasoning_accepted_primary_count: 0,
        reasoning_accepted_fallback_count: 0,
        reasoning_primary_profile_counts: Vec::new(),
        reasoning_fallback_profile_counts: Vec::new(),
        reasoning_accepted_profile_counts: Vec::new(),
        reasoning_failed_attempt_profile_counts: Vec::new(),
    };
    for run in runs {
        add_review_schedule_status(&mut rollup, &run.status)?;
        add_review_schedule_reasoning_to_rollup(&mut rollup, run)?;
        if let Some(path) = run.review_dashboard_path.as_ref() {
            let dashboard_path = PathBuf::from(path);
            let dashboard: ReviewDashboardReport = read_json_file(&dashboard_path)?;
            add_review_dashboard_to_rollup(&mut rollup, &dashboard)?;
        }
    }
    rollup.failure_code_counts = review_schedule_failure_code_counts(runs)?;
    Ok(rollup)
}

fn review_schedule_index_report(
    state_dir: &Path,
    index_report_path: &Path,
    schedule_report_path: &Path,
    rollup_report_path: &Path,
    retention_run_count: u32,
) -> Result<ReviewScheduleIndexReport> {
    let current_entry = ReviewScheduleIndexEntry {
        schedule_report_path: schedule_report_path.display().to_string(),
        rollup_report_path: rollup_report_path.display().to_string(),
    };
    let mut retained_rollups = if index_report_path.exists() {
        let existing_path = index_report_path.to_path_buf();
        let existing_index: ReviewScheduleIndexReport = read_json_file(&existing_path)?;
        existing_index.retained_rollups
    } else {
        Vec::new()
    };
    retained_rollups.push(current_entry.clone());
    retained_rollups.dedup_by(|left, right| {
        left.schedule_report_path == right.schedule_report_path
            && left.rollup_report_path == right.rollup_report_path
    });
    let max_retained_count = if retention_run_count == 0 {
        1
    } else {
        retention_run_count
    };
    let max_retained_count = usize::try_from(max_retained_count).map_err(|error| {
        remora_core::Error::InvalidPolicy {
            field: "review_schedule.index_retention",
            reason: error.to_string(),
        }
    })?;
    if retained_rollups.len() > max_retained_count {
        let remove_count = retained_rollups.len() - max_retained_count;
        retained_rollups.drain(0..remove_count);
    }
    Ok(ReviewScheduleIndexReport {
        command: "review-schedule-index".to_owned(),
        state_dir: state_dir.display().to_string(),
        latest_schedule_report_path: current_entry.schedule_report_path,
        latest_rollup_report_path: current_entry.rollup_report_path,
        retained_rollups,
    })
}

fn add_review_schedule_status(rollup: &mut ReviewScheduleRollupReport, status: &str) -> Result<()> {
    match status {
        "planned" => rollup.planned_count = checked_add_u32(rollup.planned_count, 1)?,
        "ok" => rollup.ok_count = checked_add_u32(rollup.ok_count, 1)?,
        "failed" => rollup.failed_count = checked_add_u32(rollup.failed_count, 1)?,
        _ => {}
    }
    Ok(())
}

fn review_schedule_failure_code_for_run(
    run: &ReviewScheduleRunReport,
) -> Option<ReviewScheduleFailureCode> {
    if let Some(failure_code) = run.failure_code {
        return Some(failure_code);
    }
    if run.status == "failed" {
        return Some(
            run.error
                .as_deref()
                .map(review_schedule_failure_code_from_text)
                .unwrap_or(ReviewScheduleFailureCode::Other),
        );
    }
    None
}

fn review_schedule_failure_code_counts(
    runs: &[ReviewScheduleRunReport],
) -> Result<Vec<ReviewScheduleFailureCodeCount>> {
    let mut totals = Vec::new();
    for failure_code in [
        ReviewScheduleFailureCode::ConfigError,
        ReviewScheduleFailureCode::LockContention,
        ReviewScheduleFailureCode::ProviderFailure,
        ReviewScheduleFailureCode::ChildReviewFailure,
        ReviewScheduleFailureCode::Other,
    ] {
        let mut count = 0;
        for run in runs {
            if review_schedule_failure_code_for_run(run) == Some(failure_code) {
                count = checked_add_u32(count, 1)?;
            }
        }
        if count > 0 {
            totals.push(ReviewScheduleFailureCodeCount {
                failure_code,
                count,
            });
        }
    }
    Ok(totals)
}

fn review_schedule_child_failure_code(error: &remora_core::Error) -> ReviewScheduleFailureCode {
    match error {
        remora_core::Error::InvalidPolicy { field, reason } => {
            review_schedule_invalid_policy_failure_code(field, reason, true)
        }
        remora_core::Error::CapabilityMismatch { .. } => ReviewScheduleFailureCode::ConfigError,
        remora_core::Error::InvalidBound { .. }
        | remora_core::Error::BoundExceeded { .. } => {
            ReviewScheduleFailureCode::ChildReviewFailure
        }
    }
}

fn review_schedule_failure_code_from_text(error: &str) -> ReviewScheduleFailureCode {
    let lower = error.to_ascii_lowercase();
    if lower.contains("another scheduled review run is already active") {
        return ReviewScheduleFailureCode::LockContention;
    }
    if lower.contains("github")
        || lower.contains("gitlab")
        || lower.contains("forgejo")
        || lower.contains("gitea")
        || lower.contains("provider")
        || lower.contains("token")
        || lower.contains("http")
    {
        return ReviewScheduleFailureCode::ProviderFailure;
    }
    if lower.contains("config") || lower.contains("schedule.") || lower.contains("operator") {
        return ReviewScheduleFailureCode::ConfigError;
    }
    ReviewScheduleFailureCode::Other
}

fn review_schedule_invalid_policy_failure_code(
    field: &str,
    reason: &str,
    is_child_run: bool,
) -> ReviewScheduleFailureCode {
    if field == "review_schedule.lock" {
        return ReviewScheduleFailureCode::LockContention;
    }
    if field.contains("github")
        || field.contains("gitlab")
        || field.contains("forgejo")
        || field.contains("gitea")
        || field.contains("provider")
        || field.contains("token")
        || reason.contains("HTTP")
    {
        return ReviewScheduleFailureCode::ProviderFailure;
    }
    if field.contains("config") || field.starts_with("schedule.") || field.contains("reasoning") {
        return ReviewScheduleFailureCode::ConfigError;
    }
    if is_child_run {
        return ReviewScheduleFailureCode::ChildReviewFailure;
    }
    ReviewScheduleFailureCode::Other
}

fn add_review_dashboard_to_rollup(
    rollup: &mut ReviewScheduleRollupReport,
    dashboard: &ReviewDashboardReport,
) -> Result<()> {
    rollup.dashboard_count = checked_add_u32(rollup.dashboard_count, 1)?;
    rollup.finding_count = checked_add_u32(rollup.finding_count, dashboard.finding_count)?;
    rollup.effect_count = checked_add_u32(rollup.effect_count, dashboard.effect_count)?;
    rollup.escalation_note_count = checked_add_u32(
        rollup.escalation_note_count,
        dashboard.escalation_note_count,
    )?;
    rollup.total_anchor_count =
        checked_add_u32(rollup.total_anchor_count, dashboard.total_anchor_count)?;
    rollup.left_anchor_count =
        checked_add_u32(rollup.left_anchor_count, dashboard.left_anchor_count)?;
    rollup.right_anchor_count =
        checked_add_u32(rollup.right_anchor_count, dashboard.right_anchor_count)?;
    rollup.files_with_anchors =
        checked_add_u32(rollup.files_with_anchors, dashboard.files_with_anchors)?;
    rollup.posted_comment_count =
        checked_add_u32(rollup.posted_comment_count, dashboard.posted_comment_count)?;
    add_escalation_reason_code_counts(
        &mut rollup.escalation_reason_code_counts,
        &dashboard.escalation_reason_code_counts,
    )?;
    add_routing_reason_code_counts(
        &mut rollup.routing_reason_code_counts,
        &dashboard.routing_reason_code_counts,
    )?;
    Ok(())
}

fn add_escalation_reason_code_counts(
    totals: &mut Vec<ReviewEscalationReasonCodeCount>,
    incoming: &[ReviewEscalationReasonCodeCount],
) -> Result<()> {
    for count in incoming {
        add_escalation_reason_code_count(totals, count.reason_code, count.count)?;
    }
    Ok(())
}

fn add_escalation_reason_code_count(
    totals: &mut Vec<ReviewEscalationReasonCodeCount>,
    reason_code: ReviewEscalationReasonCode,
    count: u32,
) -> Result<()> {
    if let Some(total) = totals
        .iter_mut()
        .find(|total| total.reason_code == reason_code)
    {
        total.count = checked_add_u32(total.count, count)?;
    } else if count > 0 {
        totals.push(ReviewEscalationReasonCodeCount { reason_code, count });
    }
    Ok(())
}

fn add_routing_reason_code_counts(
    totals: &mut Vec<ReviewCommentRoutingReasonCodeCount>,
    incoming: &[ReviewCommentRoutingReasonCodeCount],
) -> Result<()> {
    for count in incoming {
        add_routing_reason_code_count(totals, count.routing_reason_code, count.count)?;
    }
    Ok(())
}

fn add_routing_reason_code_count(
    totals: &mut Vec<ReviewCommentRoutingReasonCodeCount>,
    routing_reason_code: ReviewCommentRoutingReasonCode,
    count: u32,
) -> Result<()> {
    if let Some(total) = totals
        .iter_mut()
        .find(|total| total.routing_reason_code == routing_reason_code)
    {
        total.count = checked_add_u32(total.count, count)?;
    } else if count > 0 {
        totals.push(ReviewCommentRoutingReasonCodeCount {
            routing_reason_code,
            count,
        });
    }
    Ok(())
}

fn selected_reasoning_policy<'a>(
    base_config: &'a OperatorConfig,
    entry: &'a ScheduledReviewEntry<'_>,
) -> Result<&'a ReasoningOperatorPolicy> {
    selected_repository_reasoning_policy(base_config, entry.repository)
}

fn selected_repository_reasoning_policy<'a>(
    base_config: &'a OperatorConfig,
    repository: &'a ScheduledReviewRepository,
) -> Result<&'a ReasoningOperatorPolicy> {
    if repository.reasoning.is_some() && repository.reasoning_profile.is_some() {
        return invalid_policy(
            "schedule.repositories.reasoning_profile",
            "repository must not set both reasoning and reasoning_profile",
        );
    }
    if let Some(profile) = repository.reasoning_profile.as_deref() {
        return base_config.reasoning_profiles.get(profile).ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "schedule.repositories.reasoning_profile",
                reason: format!("unknown reasoning profile `{profile}`"),
            }
        });
    }
    Ok(repository.reasoning.as_ref().unwrap_or(&base_config.reasoning))
}

fn scheduled_reasoning_cli_name(
    base_config: &OperatorConfig,
    entry: &ScheduledReviewEntry<'_>,
) -> Result<String> {
    let policy = selected_reasoning_policy(base_config, entry)?;
    let config = reasoning_cli_config_from_policy(base_config.bounds, &base_config.reasoning_profiles, policy)?;
    Ok(config.command_template.name.to_owned())
}

fn scheduled_reasoning_primary_profile(
    base_config: &OperatorConfig,
    entry: &ScheduledReviewEntry<'_>,
) -> Result<Option<String>> {
    if let Some(profile) = entry.repository.reasoning_profile.as_ref() {
        return Ok(Some(profile.clone()));
    }
    Ok(selected_reasoning_policy(base_config, entry)?.profile.clone())
}

fn scheduled_reasoning_model(
    base_config: &OperatorConfig,
    entry: &ScheduledReviewEntry<'_>,
) -> Result<Option<String>> {
    Ok(selected_reasoning_policy(base_config, entry)?.model.clone())
}

fn scheduled_reasoning_provider(
    base_config: &OperatorConfig,
    entry: &ScheduledReviewEntry<'_>,
) -> Result<Option<String>> {
    Ok(selected_reasoning_policy(base_config, entry)?.provider.clone())
}

fn scheduled_reasoning_fallbacks(
    base_config: &OperatorConfig,
    entry: &ScheduledReviewEntry<'_>,
) -> Result<Vec<String>> {
    Ok(selected_reasoning_policy(base_config, entry)?.fallbacks.clone())
}

fn run_review_orchestration_from_input(
    config: &OperatorConfig,
    input_source: &str,
    state_dir: &Path,
    input: Result<CodeReviewInput>,
    hermes_mode: Option<ReasoningStageMode>,
    publish_mode: Option<PublishStageMode>,
) -> Result<ReviewOrchestrationReport> {
    let input = input?;
    if input.bounds != config.bounds {
        return invalid_policy(
            "review_orchestrate.config.bounds",
            "review input bounds must match operator config bounds",
        );
    }
    fs::create_dir_all(state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "review_orchestrate.state_dir",
        reason: error.to_string(),
    })?;
    let forge_capabilities = input.forge_capabilities;
    let mut stages = Vec::with_capacity(7);
    let review_input_path = state_dir.join("review-input.json");
    let inline_anchor_coverage_path = state_dir.join("inline-anchor-coverage.json");
    let inline_anchor_coverage = inline_anchor_coverage_report("review-orchestrate", &input)?;
    write_json_file(&review_input_path, &input)?;
    write_json_file(&inline_anchor_coverage_path, &inline_anchor_coverage)?;
    stages.push(orchestration_stage("review-input", &review_input_path));
    stages.push(orchestration_stage(
        "inline-anchor-coverage",
        &inline_anchor_coverage_path,
    ));

    let plan = plan_code_review_run(input)?;
    let hermes_requests = extract_reasoning_requests("review-orchestrate", &plan.effects)?;
    let hermes_requests_path = state_dir.join("review-hermes-requests.json");
    write_json_file(&hermes_requests_path, &hermes_requests)?;
    stages.push(orchestration_stage(
        "review-hermes-requests",
        &hermes_requests_path,
    ));

    let hermes_report = if let Some(mode) = hermes_mode {
        let hermes_config = reasoning_cli_config_from_policy(config.bounds, &config.reasoning_profiles, &config.reasoning)?;
        let client = ReasoningCliClient::new(hermes_config);
        let report = run_reasoning_stage(&client, &hermes_requests, mode)?;
        let path = state_dir.join("review-hermes-report.json");
        write_json_file(&path, &report)?;
        stages.push(orchestration_stage("review-hermes", &path));
        fail_closed_on_reasoning_stage_failure(&report)?;
        Some((path.display().to_string(), report))
    } else {
        None
    };

    let publication_report = if let Some(mode) = publish_mode {
        let report = match mode {
            PublishStageMode::DryRun => {
                publish_review_effects_dry_run(&plan.repository, forge_capabilities, &plan.effects)?
            }
            PublishStageMode::Execute => {
                publish_review_effects_execute(&plan.repository, Some(config), &plan.effects)?
            }
        };
        let path = state_dir.join("review-publish-report.json");
        write_json_file(&path, &report)?;
        stages.push(orchestration_stage("review-publish", &path));
        Some((path.display().to_string(), report))
    } else {
        None
    };

    let escalation_notes = review_escalation_notes(&plan.effects)?;
    let escalation_reason_code_counts = review_escalation_reason_code_counts(&escalation_notes);
    let report = ReviewRunReport {
        command: "review".to_owned(),
        mode: "orchestrate".to_owned(),
        repository: plan.repository.clone(),
        change_request_id: plan.change_request.id.clone(),
        finding_count: bounded_u32(plan.findings.len())?,
        effect_count: bounded_u32(plan.effects.len())?,
        escalation_note_count: bounded_u32(escalation_notes.len())?,
        escalation_reason_code_counts,
        escalation_notes,
        plan,
        hermes_requests,
        hermes_report: hermes_report.as_ref().map(|(_path, report)| report.clone()),
        publication_report: publication_report
            .as_ref()
            .map(|(_path, report)| report.clone()),
    };
    let review_report_path = state_dir.join("review-report.json");
    write_json_file(&review_report_path, &report)?;
    stages.push(orchestration_stage("review", &review_report_path));

    let publish_report_path = publication_report
        .as_ref()
        .map(|(path, _report)| path.as_str());
    let review_dashboard_path = state_dir.join("review-dashboard.json");
    let review_dashboard = review_dashboard_report(
        &review_report_path,
        &inline_anchor_coverage_path,
        publish_report_path,
        &report,
        &inline_anchor_coverage,
    );
    write_json_file(&review_dashboard_path, &review_dashboard)?;
    stages.push(orchestration_stage(
        "review-dashboard",
        &review_dashboard_path,
    ));

    write_review_product_report(state_dir, Some(state_dir))?;
    let review_product_report_path = state_dir.join("review-product-report.json");
    stages.push(orchestration_stage(
        "review-product-report",
        &review_product_report_path,
    ));

    let orchestration_report = ReviewOrchestrationReport {
        command: "review-orchestrate".to_owned(),
        input_source: input_source.to_owned(),
        state_dir: state_dir.display().to_string(),
        review_input_path: review_input_path.display().to_string(),
        inline_anchor_coverage_path: inline_anchor_coverage_path.display().to_string(),
        review_report_path: review_report_path.display().to_string(),
        review_dashboard_path: review_dashboard_path.display().to_string(),
        review_product_report_path: review_product_report_path.display().to_string(),
        review_product_template_path: Some(REVIEW_PRODUCT_TEMPLATE_PATH.to_owned()),
        hermes_requests_path: hermes_requests_path.display().to_string(),
        hermes_report_path: hermes_report.map(|(path, _report)| path),
        publish_report_path: publication_report.map(|(path, _report)| path),
        stage_count: bounded_u32(stages.len())?,
        stages,
    };
    let orchestration_report_path = state_dir.join("review-orchestration-report.json");
    write_json_file(&orchestration_report_path, &orchestration_report)?;
    Ok(orchestration_report)
}

fn scheduled_run_dir_name(index: usize, entry: &ScheduledReviewEntry<'_>) -> Result<String> {
    Ok(format!(
        "{:04}-{}-{}-{}",
        index,
        safe_path_component(&entry.provider_config.owner)?,
        safe_path_component(&entry.provider_config.repository)?,
        safe_path_component(&entry.change_request_id)?
    ))
}

fn safe_path_component(value: &str) -> Result<String> {
    validate_non_empty_cli("review_schedule.path_component", value)?;
    let mut output = String::new();
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            output.push(ch);
        } else {
            output.push('-');
        }
    }
    if output.len() > 64 {
        output.truncate(64);
    }
    Ok(output)
}

fn apply_review_schedule_retention(runs_dir: &Path, keep: u32) -> Result<Vec<String>> {
    if keep == 0 {
        return Ok(Vec::new());
    }
    let mut dirs = Vec::new();
    for entry in fs::read_dir(runs_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "review_schedule.retention",
        reason: error.to_string(),
    })? {
        let entry = entry.map_err(|error| remora_core::Error::InvalidPolicy {
            field: "review_schedule.retention",
            reason: error.to_string(),
        })?;
        let file_type =
            entry
                .file_type()
                .map_err(|error| remora_core::Error::InvalidPolicy {
                    field: "review_schedule.retention",
                    reason: error.to_string(),
                })?;
        if file_type.is_dir() {
            dirs.push(entry.path());
        }
    }
    dirs.sort();
    let keep = keep as usize;
    if dirs.len() <= keep {
        return Ok(Vec::new());
    }
    let remove_count = dirs.len() - keep;
    let mut removed = Vec::new();
    for path in dirs.into_iter().take(remove_count) {
        fs::remove_dir_all(&path).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "review_schedule.retention",
            reason: error.to_string(),
        })?;
        removed.push(path.display().to_string());
    }
    Ok(removed)
}

fn fetch_review_input_from_provider(
    config: &OperatorConfig,
    change_request_id: &str,
    observed_at_unix_ms: u64,
) -> Result<CodeReviewInput> {
    validate_non_empty_cli("review_fetch.change_request", change_request_id)?;
    let provider = require_enabled_publication(&config.publication)?;
    let provider_config = require_provider_config(&config.publication, provider)?;
    let forge = forge_kind_for_provider(provider);
    match provider {
        ProviderKind::Forgejo | ProviderKind::Gitea => {
            let adapter_config = forgejo_adapter_config(provider_config, config.forge_capabilities);
            let transport = UreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = ForgejoForgeClient::new(adapter_config, transport);
            client.fetch_code_review_input(
                forge,
                change_request_id,
                config.bounds,
                review_policy_from_config(config),
                observed_at_unix_ms,
            )
        }
        ProviderKind::GitHub => {
            let adapter_config = github_adapter_config(provider_config, config.forge_capabilities);
            let transport = GithubUreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = GithubForgeClient::new(adapter_config, transport);
            client.fetch_code_review_input(
                forge,
                change_request_id,
                config.bounds,
                review_policy_from_config(config),
                observed_at_unix_ms,
            )
        }
        ProviderKind::GitLab => {
            let adapter_config = gitlab_adapter_config(provider_config, config.forge_capabilities);
            let transport = GitlabUreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = GitlabForgeClient::new(adapter_config, transport);
            client.fetch_code_review_input(
                change_request_id,
                config.bounds,
                review_policy_from_config(config),
                observed_at_unix_ms,
            )
        }
        ProviderKind::PlainGit => missing_forge_capability("review_fetch.provider"),
    }
}

fn parse_review_publish_stage_mode(
    options: &ParsedOptions<'_>,
) -> Result<Option<PublishStageMode>> {
    let dry_run = options.has_flag("--publish-dry-run");
    let execute = options.has_flag("--publish-execute");
    if dry_run && execute {
        return invalid_policy(
            "review_publish_stage_mode",
            "review-orchestrate requires at most one of --publish-dry-run or --publish-execute",
        );
    }
    Ok(match (dry_run, execute) {
        (true, false) => Some(PublishStageMode::DryRun),
        (false, true) => Some(PublishStageMode::Execute),
        _ => None,
    })
}

fn run_review(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let input_path = require_path(&options, "--input")?;
    let input: CodeReviewInput = read_json_file(&input_path)?;
    let bounds = input.bounds;
    let forge_capabilities = input.forge_capabilities;
    let operator_config = read_optional_operator_config(&options)?;
    if let Some(config) = operator_config.as_ref()
        && config.bounds != bounds
    {
        return invalid_policy(
            "review.config.bounds",
            "review input bounds must match operator config bounds when config is supplied",
        );
    }
    let mode = parse_review_mode(&options)?;
    let plan = plan_code_review_run(input)?;
    let hermes_requests = extract_reasoning_requests("review", &plan.effects)?;
    let hermes_report = match mode {
        ReviewMode::ReasoningDryRun => {
            let config = reasoning_cli_config_from_options(
                &options,
                bounds,
                operator_config.as_ref().map(|config| &config.reasoning),
            )?;
            let client = ReasoningCliClient::new(config);
            Some(run_reasoning_stage(
                &client,
                &hermes_requests,
                ReasoningStageMode::DryRun,
            )?)
        }
        ReviewMode::ReasoningExecute => {
            let config = reasoning_cli_config_from_options(
                &options,
                bounds,
                operator_config.as_ref().map(|config| &config.reasoning),
            )?;
            let client = ReasoningCliClient::new(config);
            let report = run_reasoning_stage(
                &client,
                &hermes_requests,
                ReasoningStageMode::Execute,
            )?;
            fail_closed_on_reasoning_stage_failure(&report)?;
            Some(report)
        }
        ReviewMode::DryRun | ReviewMode::PublishDryRun | ReviewMode::PublishExecute => None,
    };
    let publication_report = match mode {
        ReviewMode::PublishDryRun => Some(publish_review_effects_dry_run(
            &plan.repository,
            forge_capabilities,
            &plan.effects,
        )?),
        ReviewMode::PublishExecute => Some(publish_review_effects_execute(
            &plan.repository,
            operator_config.as_ref(),
            &plan.effects,
        )?),
        ReviewMode::DryRun | ReviewMode::ReasoningDryRun | ReviewMode::ReasoningExecute => None,
    };
    let escalation_notes = review_escalation_notes(&plan.effects)?;
    let escalation_reason_code_counts = review_escalation_reason_code_counts(&escalation_notes);
    let report = ReviewRunReport {
        command: "review".to_owned(),
        mode: review_mode_name(mode).to_owned(),
        repository: plan.repository.clone(),
        change_request_id: plan.change_request.id.clone(),
        finding_count: bounded_u32(plan.findings.len())?,
        effect_count: bounded_u32(plan.effects.len())?,
        escalation_note_count: bounded_u32(escalation_notes.len())?,
        escalation_reason_code_counts,
        escalation_notes,
        plan,
        hermes_requests,
        hermes_report,
        publication_report,
    };
    to_json(&report)
}

fn parse_review_mode(options: &ParsedOptions<'_>) -> Result<ReviewMode> {
    let modes = [
        (&["--dry-run"][..], ReviewMode::DryRun),
        (
            &["--reasoning-dry-run", "--hermes-dry-run"][..],
            ReviewMode::ReasoningDryRun,
        ),
        (
            &["--reasoning-execute", "--hermes-execute"][..],
            ReviewMode::ReasoningExecute,
        ),
        (&["--publish-dry-run"][..], ReviewMode::PublishDryRun),
        (&["--publish-execute"][..], ReviewMode::PublishExecute),
    ];
    let mut selected = None;
    for (flags, mode) in modes {
        if options.has_any_flag(flags) {
            if selected.is_some() {
                return invalid_policy(
                    "review.mode",
                    "review requires exactly one of --dry-run, --reasoning-dry-run/--hermes-dry-run, --reasoning-execute/--hermes-execute, --publish-dry-run, or --publish-execute",
                );
            }
            selected = Some(mode);
        }
    }
    match selected {
        Some(mode) => Ok(mode),
        None => invalid_policy(
            "review.mode",
            "review requires exactly one of --dry-run, --reasoning-dry-run/--hermes-dry-run, --reasoning-execute/--hermes-execute, --publish-dry-run, or --publish-execute",
        ),
    }
}

fn review_mode_name(mode: ReviewMode) -> &'static str {
    match mode {
        ReviewMode::DryRun => "dry-run",
        ReviewMode::ReasoningDryRun => "reasoning-dry-run",
        ReviewMode::ReasoningExecute => "reasoning-execute",
        ReviewMode::PublishDryRun => "publish-dry-run",
        ReviewMode::PublishExecute => "publish-execute",
    }
}

fn publish_review_effects_dry_run(
    repository: &RepositoryRef,
    capabilities: ForgeCapabilities,
    effects: &[Effect],
) -> Result<ReviewPublicationReport> {
    let client = InMemoryForgeClient::new(capabilities);
    publish_review_effects_with_client(repository, &client, effects, "dry-run", true)
}

fn publish_review_effects_execute(
    review_repository: &RepositoryRef,
    config: Option<&OperatorConfig>,
    effects: &[Effect],
) -> Result<ReviewPublicationReport> {
    let config = config.ok_or(remora_core::Error::InvalidPolicy {
        field: "review.config",
        reason: "review --publish-execute requires --config with enabled provider publication"
            .to_owned(),
    })?;
    let provider = require_enabled_publication(&config.publication)?;
    let provider_config = require_provider_config(&config.publication, provider)?;
    let provider_repository = repository_from_publication(provider, provider_config);
    validate_review_repository_matches_publication(review_repository, &provider_repository)?;
    validate_review_effects_supported_for_provider(effects)?;
    match provider {
        ProviderKind::Forgejo | ProviderKind::Gitea => {
            let adapter_config = forgejo_adapter_config(provider_config, config.forge_capabilities);
            let transport = UreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = ForgejoForgeClient::new(adapter_config, transport);
            publish_review_effects_with_client(
                review_repository,
                &client,
                effects,
                "execute",
                false,
            )
        }
        ProviderKind::GitHub => {
            let adapter_config = github_adapter_config(provider_config, config.forge_capabilities);
            let transport = GithubUreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = GithubForgeClient::new(adapter_config, transport);
            publish_review_effects_with_client(
                review_repository,
                &client,
                effects,
                "execute",
                false,
            )
        }
        ProviderKind::GitLab => {
            let adapter_config = gitlab_adapter_config(provider_config, config.forge_capabilities);
            let transport = GitlabUreqHttpTransport::new(
                std::time::Duration::from_secs(30),
                provider_config.max_response_bytes,
            );
            let client = GitlabForgeClient::new(adapter_config, transport);
            publish_review_effects_with_client(
                review_repository,
                &client,
                effects,
                "execute",
                false,
            )
        }
        ProviderKind::PlainGit => missing_forge_capability("review_publish.provider"),
    }
}

fn review_comment_routing_reason_code(
    comment: &ReviewCommentDraft,
    channel: ReviewCommentPublicationChannel,
) -> ReviewCommentRoutingReasonCode {
    if channel == ReviewCommentPublicationChannel::Inline {
        return ReviewCommentRoutingReasonCode::InlinePosted;
    }

    let Some(anchor) = &comment.inline_anchor else {
        return ReviewCommentRoutingReasonCode::MissingInlineAnchor;
    };

    if anchor.start_line.is_some() || anchor.start_side.is_some() {
        return ReviewCommentRoutingReasonCode::RangeUnsupported;
    }

    ReviewCommentRoutingReasonCode::ProviderInlineUnavailable
}

fn review_comment_routing_reason_code_counts(
    details: &[ReviewPublishedCommentDetail],
) -> Vec<ReviewCommentRoutingReasonCodeCount> {
    let mut inline_posted_count = 0_u32;
    let mut missing_inline_anchor_count = 0_u32;
    let mut range_unsupported_count = 0_u32;
    let mut provider_inline_unavailable_count = 0_u32;

    for detail in details {
        match detail.routing_reason_code {
            ReviewCommentRoutingReasonCode::InlinePosted => {
                inline_posted_count = inline_posted_count.saturating_add(1);
            }
            ReviewCommentRoutingReasonCode::MissingInlineAnchor => {
                missing_inline_anchor_count = missing_inline_anchor_count.saturating_add(1);
            }
            ReviewCommentRoutingReasonCode::RangeUnsupported => {
                range_unsupported_count = range_unsupported_count.saturating_add(1);
            }
            ReviewCommentRoutingReasonCode::ProviderInlineUnavailable => {
                provider_inline_unavailable_count =
                    provider_inline_unavailable_count.saturating_add(1);
            }
        }
    }

    let mut counts = Vec::with_capacity(4);
    if inline_posted_count > 0 {
        counts.push(ReviewCommentRoutingReasonCodeCount {
            routing_reason_code: ReviewCommentRoutingReasonCode::InlinePosted,
            count: inline_posted_count,
        });
    }
    if missing_inline_anchor_count > 0 {
        counts.push(ReviewCommentRoutingReasonCodeCount {
            routing_reason_code: ReviewCommentRoutingReasonCode::MissingInlineAnchor,
            count: missing_inline_anchor_count,
        });
    }
    if range_unsupported_count > 0 {
        counts.push(ReviewCommentRoutingReasonCodeCount {
            routing_reason_code: ReviewCommentRoutingReasonCode::RangeUnsupported,
            count: range_unsupported_count,
        });
    }
    if provider_inline_unavailable_count > 0 {
        counts.push(ReviewCommentRoutingReasonCodeCount {
            routing_reason_code: ReviewCommentRoutingReasonCode::ProviderInlineUnavailable,
            count: provider_inline_unavailable_count,
        });
    }
    counts
}

fn publish_review_effects_with_client(
    repository: &RepositoryRef,
    client: &impl ForgeClient,
    effects: &[Effect],
    mode: &str,
    allow_patch_artifacts: bool,
) -> Result<ReviewPublicationReport> {
    let mut skipped_effect_count = 0u32;
    let mut comment_urls = Vec::new();
    let mut comment_details = Vec::new();
    let mut review_urls = Vec::new();
    let mut patch_artifacts = Vec::new();
    for effect in effects {
        match effect {
            Effect::PostReviewComment { comment } => {
                let result = client.post_review_comment(repository, comment)?;
                let routing_reason_code =
                    review_comment_routing_reason_code(comment, result.channel);
                comment_urls.push(result.url.clone());
                comment_details.push(ReviewPublishedCommentDetail {
                    id: result.id,
                    url: result.url,
                    channel: result.channel,
                    routing_reason_code,
                });
            }
            Effect::SubmitReview { summary } => {
                let result = client.submit_review(repository, summary)?;
                review_urls.push(result.url);
            }
            Effect::ProduceReviewPatch { patch } => {
                if !allow_patch_artifacts {
                    return invalid_policy(
                        "review.publish_execute.patch",
                        "provider-backed review patch publication is not implemented",
                    );
                }
                let result = client.publish_review_patch(repository, patch)?;
                patch_artifacts.push(result.artifact_path);
            }
            _ => {
                skipped_effect_count = skipped_effect_count.saturating_add(1);
            }
        }
    }
    let routing_reason_code_counts = review_comment_routing_reason_code_counts(&comment_details);
    Ok(ReviewPublicationReport {
        mode: mode.to_owned(),
        posted_comment_count: bounded_u32(comment_urls.len())?,
        submitted_review_count: bounded_u32(review_urls.len())?,
        patch_artifact_count: bounded_u32(patch_artifacts.len())?,
        skipped_effect_count,
        comment_urls,
        routing_reason_code_counts,
        comment_details,
        review_urls,
        patch_artifacts,
    })
}

fn validate_review_repository_matches_publication(
    review_repository: &RepositoryRef,
    provider_repository: &RepositoryRef,
) -> Result<()> {
    if review_repository.forge != provider_repository.forge
        || review_repository.owner != provider_repository.owner
        || review_repository.name != provider_repository.name
        || review_repository.default_branch.value != provider_repository.default_branch.value
    {
        return invalid_policy(
            "review.repository",
            "review input repository must match configured provider publication repository",
        );
    }
    Ok(())
}

fn validate_review_effects_supported_for_provider(effects: &[Effect]) -> Result<()> {
    for effect in effects {
        if matches!(effect, Effect::ProduceReviewPatch { .. }) {
            return invalid_policy(
                "review.publish_execute.patch",
                "provider-backed review patch publication is not implemented",
            );
        }
    }
    Ok(())
}

fn run_reasoning(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let is_dry_run = options.has_flag("--dry-run");
    let should_execute = options.has_flag("--execute");
    validate_reasoning_mode(is_dry_run, should_execute)?;
    let request_path = require_path(&options, "--request")?;
    let request: HermesRequest = read_json_file(&request_path)?;
    let operator_config = if let Some(config_path) = options.path_value("--config")? {
        let config: OperatorConfig = read_json_file(&config_path)?;
        validate_operator_config(&config)?;
        Some(config)
    } else {
        None
    };
    let bounds = operator_config
        .as_ref()
        .map_or_else(RunBounds::conservative_default, |config| config.bounds);
    let config = reasoning_cli_config_from_options(
        &options,
        bounds,
        operator_config.as_ref().map(|config| &config.reasoning),
    )?;
    let client = ReasoningCliClient::new(config);
    client.validate_request(&request)?;
    let report = run_reasoning_request(
        &client,
        client.command_template_name(),
        &request,
        if is_dry_run {
            ReasoningStageMode::DryRun
        } else {
            ReasoningStageMode::Execute
        },
    )?;
    to_json(&report)
}

fn run_reasoning_request<R: ReasoningCommandRunner>(
    client: &ReasoningCliClient<R>,
    command: &str,
    request: &HermesRequest,
    mode: ReasoningStageMode,
) -> Result<ReasoningAskReport> {
    match mode {
        ReasoningStageMode::DryRun => Ok(ReasoningAskReport {
            command: command.to_owned(),
            mode: "dry-run".to_owned(),
            purpose: request.purpose,
            status: format!("request validated; {command} was not invoked"),
            raw_response: None,
            validated_summary: None,
            typed_response: None,
            attempts: vec![client.primary_attempt_evidence("validated_not_invoked")],
            accepted_attempt_index: None,
        }),
        ReasoningStageMode::Execute => {
            match client.ask_with_attempt_evidence(request) {
                Ok(response) => Ok(ReasoningAskReport {
                    command: command.to_owned(),
                    mode: "execute".to_owned(),
                    purpose: request.purpose,
                    status: "validated".to_owned(),
                    raw_response: Some(response.response.raw_response),
                    validated_summary: Some(response.response.validated_summary),
                    typed_response: Some(response.response.typed_response),
                    attempts: response.attempts,
                    accepted_attempt_index: Some(response.accepted_attempt_index),
                }),
                Err(failure) => Ok(ReasoningAskReport {
                    command: command.to_owned(),
                    mode: "execute".to_owned(),
                    purpose: request.purpose,
                    status: format!("failed: {}", failure.error),
                    raw_response: None,
                    validated_summary: None,
                    typed_response: None,
                    attempts: failure.attempts,
                    accepted_attempt_index: None,
                }),
            }
        }
    }
}

fn validate_reasoning_mode(is_dry_run: bool, should_execute: bool) -> Result<()> {
    if is_dry_run == should_execute {
        return invalid_policy(
            "reasoning_mode",
            "reasoning requires exactly one of --dry-run or --execute",
        );
    }
    Ok(())
}

fn reasoning_cli_config_from_options(
    options: &ParsedOptions<'_>,
    bounds: RunBounds,
    reasoning_policy: Option<&ReasoningOperatorPolicy>,
) -> Result<ReasoningCliConfig> {
    let mut config = if let Some(policy) = reasoning_policy {
        reasoning_cli_config_from_policy(bounds, &BTreeMap::new(), policy)?
    } else {
        ReasoningCliConfig::default_for_bounds(bounds)
    };
    if let Some(binary) = options.string_value("--binary") {
        config.binary = binary.to_owned();
    }
    if let Some(cli) = options.string_value("--cli") {
        config.command_template = ReasoningCliProfile::parse(cli)?.command_template();
    }
    if let Some(model) = options.string_value("--model") {
        config.model = Some(model.to_owned());
    }
    if let Some(provider) = options.string_value("--provider") {
        config.provider = Some(provider.to_owned());
    }
    if let Some(toolsets) = options.string_value("--toolsets") {
        config.toolsets = Some(toolsets.to_owned());
    }
    if let Some(timeout_secs) = options.u32_value("--timeout-secs")? {
        config.timeout_secs = u64::from(timeout_secs);
    }
    if let Some(max_stdout_bytes) = options.u32_value("--max-stdout-bytes")? {
        config.max_stdout_bytes = max_stdout_bytes;
    }
    if let Some(max_stderr_bytes) = options.u32_value("--max-stderr-bytes")? {
        config.max_stderr_bytes = max_stderr_bytes;
    }
    config.validate()?;
    Ok(config)
}

fn run_orchestrate(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let is_dry_run = options.has_flag("--dry-run");
    let should_execute = options.has_flag("--execute");
    validate_apply_mode(is_dry_run, should_execute, &options)?;
    let publish_mode = parse_publish_stage_mode(&options, should_execute)?;
    let hermes_mode = parse_reasoning_stage_mode(&options)?;
    let plan_input_path = require_path(&options, "--plan-input")?;
    let config_path = require_path(&options, "--config")?;
    let state_dir = require_path(&options, "--state-dir")?;
    let root = require_path(&options, "--root")?;
    let config: OperatorConfig = read_json_file(&config_path)?;
    validate_operator_config(&config)?;
    fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "--state-dir",
        reason: error.to_string(),
    })?;

    let mut stages = Vec::with_capacity(4);
    let scan_report_path = if let Some(scan_root) = options.path_value("--scan-root")? {
        let cargo_limits = CargoDiscoveryLimits {
            max_depth: options.u32_value("--max-depth")?.unwrap_or(12),
            max_manifests: options.u32_value("--max-manifests")?.unwrap_or(256),
        };
        let nix_limits = NixFlakeDiscoveryLimits {
            max_depth: cargo_limits.max_depth,
            max_manifests: cargo_limits.max_manifests,
        };
        let cargo_discovery = CargoManifestDiscovery::new(scan_root.clone(), cargo_limits)?;
        let nix_discovery = NixFlakeDiscovery::new(scan_root.clone(), nix_limits)?;
        let mut manifests = cargo_discovery.discover()?;
        manifests.extend(nix_discovery.discover()?);
        manifests.sort_by(|left, right| left.manifest_path.cmp(&right.manifest_path));
        let report = ScanReport {
            command: "scan".to_owned(),
            root: scan_root.display().to_string(),
            manifest_count: bounded_u32(manifests.len())?,
            manifests,
            update_candidate_count: 0,
            update_candidates: Vec::new(),
        };
        let path = state_dir.join("scan-report.json");
        write_json_file(&path, &report)?;
        stages.push(orchestration_stage("scan", &path));
        Some(path.display().to_string())
    } else {
        None
    };

    let plan = plan_from_input_file(&plan_input_path, Some(&config))?;
    let hermes_requests = extract_reasoning_requests("orchestrate", &plan.effects)?;
    let plan_path = state_dir.join("plan.json");
    write_json_file(&plan_path, &plan)?;
    stages.push(orchestration_stage("plan", &plan_path));

    let hermes_requests_path = if hermes_requests.requests.is_empty() {
        None
    } else {
        let path = state_dir.join("hermes-requests.json");
        write_json_file(&path, &hermes_requests)?;
        stages.push(orchestration_stage("hermes-requests", &path));
        Some(path.display().to_string())
    };

    let hermes_report_path = if let Some(mode) = hermes_mode {
        let config =
            reasoning_cli_config_from_options(&options, config.bounds, Some(&config.reasoning))?;
        let client = ReasoningCliClient::new(config);
        let report = run_reasoning_stage(&client, &hermes_requests, mode)?;
        let path = state_dir.join("hermes-report.json");
        write_json_file(&path, &report)?;
        stages.push(orchestration_stage("hermes", &path));
        fail_closed_on_reasoning_stage_failure(&report)?;
        Some(path.display().to_string())
    } else {
        None
    };

    let execution_plan = build_apply_execution_plan(&root, &plan.effects, &options)?;
    let execution_report = if should_execute {
        Some(execute_command_execution_plan(
            &execution_plan,
            CommandRunnerLimits::conservative_default(),
        )?)
    } else {
        None
    };
    let apply_report = ApplyReport {
        command: "apply".to_owned(),
        mode: if should_execute { "execute" } else { "dry-run" }.to_owned(),
        effect_count: bounded_u32(plan.effects.len())?,
        effects: plan.effects,
        execution_plan,
        execution_report,
    };
    let apply_report_path = state_dir.join("apply-report.json");
    write_json_file(&apply_report_path, &apply_report)?;
    stages.push(orchestration_stage("apply", &apply_report_path));

    let publish_report_path = if let Some(mode) = publish_mode {
        let publish_report = publish_from_apply_report(
            &apply_report,
            &config,
            matches!(mode, PublishStageMode::DryRun),
        )?;
        let path = state_dir.join("publish-report.json");
        write_json_file(&path, &publish_report)?;
        stages.push(orchestration_stage("publish", &path));
        Some(path.display().to_string())
    } else {
        None
    };

    let report = OrchestrationReport {
        command: "orchestrate".to_owned(),
        mode: if should_execute { "execute" } else { "dry-run" }.to_owned(),
        state_dir: state_dir.display().to_string(),
        scan_report_path,
        plan_path: plan_path.display().to_string(),
        hermes_requests_path,
        hermes_report_path,
        apply_report_path: apply_report_path.display().to_string(),
        publish_report_path,
        stage_count: bounded_u32(stages.len())?,
        stages,
    };
    let orchestration_report_path = state_dir.join("orchestration-report.json");
    write_json_file(&orchestration_report_path, &report)?;
    to_json(&report)
}

fn parse_reasoning_stage_mode(options: &ParsedOptions<'_>) -> Result<Option<ReasoningStageMode>> {
    let dry_run = options.has_any_flag(&["--reasoning-dry-run", "--hermes-dry-run"]);
    let execute = options.has_any_flag(&["--reasoning-execute", "--hermes-execute"]);
    if dry_run && execute {
        return invalid_policy(
            "reasoning_stage_mode",
            "orchestrate requires at most one of --reasoning-dry-run/--hermes-dry-run or --reasoning-execute/--hermes-execute",
        );
    }
    if dry_run {
        return Ok(Some(ReasoningStageMode::DryRun));
    }
    if execute {
        return Ok(Some(ReasoningStageMode::Execute));
    }
    Ok(None)
}

fn extract_reasoning_requests(
    command: &str,
    effects: &[Effect],
) -> Result<ReasoningRequestsArtifact> {
    let mut requests = Vec::new();
    for (index, effect) in effects.iter().enumerate() {
        if let Effect::AskHermes { request } = effect {
            requests.push(ReasoningRequestArtifact {
                effect_index: bounded_u32(index)?,
                request: request.clone(),
            });
        }
    }
    Ok(ReasoningRequestsArtifact {
        command: command.to_owned(),
        request_count: bounded_u32(requests.len())?,
        requests,
    })
}

fn run_reasoning_stage(
    client: &ReasoningCliClient<StdReasoningCommandRunner>,
    requests: &ReasoningRequestsArtifact,
    mode: ReasoningStageMode,
) -> Result<ReasoningStageReport> {
    let mut reports = Vec::with_capacity(requests.requests.len());
    for artifact in &requests.requests {
        client.validate_request(&artifact.request)?;
        reports.push(run_reasoning_request(
            client,
            client.command_template_name(),
            &artifact.request,
            mode,
        )?);
    }
    Ok(ReasoningStageReport {
        command: "orchestrate".to_owned(),
        mode: match mode {
            ReasoningStageMode::DryRun => "dry-run".to_owned(),
            ReasoningStageMode::Execute => "execute".to_owned(),
        },
        request_count: bounded_u32(reports.len())?,
        reports,
    })
}

fn parse_publish_stage_mode(
    options: &ParsedOptions<'_>,
    should_execute_apply: bool,
) -> Result<Option<PublishStageMode>> {
    let dry_run = options.has_flag("--publish-dry-run");
    let execute = options.has_flag("--publish-execute");
    if dry_run && execute {
        return invalid_policy(
            "publish_stage_mode",
            "orchestrate requires at most one of --publish-dry-run or --publish-execute",
        );
    }
    if (dry_run || execute) && !should_execute_apply {
        return invalid_policy(
            "publish_stage_mode",
            "publish stages require orchestrate --execute so guarded apply evidence exists",
        );
    }
    Ok(match (dry_run, execute) {
        (true, false) => Some(PublishStageMode::DryRun),
        (false, true) => Some(PublishStageMode::Execute),
        _ => None,
    })
}

fn orchestration_stage(name: &str, path: &Path) -> OrchestrationStageReport {
    OrchestrationStageReport {
        name: name.to_owned(),
        status: "ok".to_owned(),
        artifact_path: path.display().to_string(),
    }
}

fn require_enabled_publication(policy: &ProviderPublicationPolicy) -> Result<ProviderKind> {
    if !policy.enabled {
        return invalid_policy(
            "publication.enabled",
            "publication must be enabled explicitly",
        );
    }
    policy.provider.ok_or(remora_core::Error::InvalidPolicy {
        field: "publication.provider",
        reason: "enabled publication requires a provider".to_owned(),
    })
}

fn require_provider_config(
    policy: &ProviderPublicationPolicy,
    provider: ProviderKind,
) -> Result<&ForgejoPublicationConfig> {
    match provider {
        ProviderKind::Forgejo | ProviderKind::Gitea => {
            policy
                .forgejo
                .as_ref()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "publication.forgejo",
                    reason: "enabled Forgejo/Gitea publication requires explicit configuration"
                        .to_owned(),
                })
        }
        ProviderKind::GitHub => {
            policy
                .github
                .as_ref()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "publication.github",
                    reason: "enabled GitHub publication requires explicit configuration".to_owned(),
                })
        }
        ProviderKind::GitLab => {
            policy
                .gitlab
                .as_ref()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "publication.gitlab",
                    reason: "enabled GitLab publication requires explicit configuration".to_owned(),
                })
        }
        ProviderKind::PlainGit => missing_forge_capability("publication.plain_git"),
    }
}

fn missing_forge_capability<T>(field: &'static str) -> Result<T> {
    invalid_policy(
        field,
        "missing-forge-capability: plain Git repositories preserve local branch/commit/diff/check artifacts for manual review and do not support change request publication",
    )
}

fn forge_kind_for_provider(provider: ProviderKind) -> ForgeKind {
    match provider {
        ProviderKind::Forgejo => ForgeKind::Forgejo,
        ProviderKind::Gitea => ForgeKind::Gitea,
        ProviderKind::GitHub => ForgeKind::GitHub,
        ProviderKind::GitLab => ForgeKind::GitLab,
        ProviderKind::PlainGit => ForgeKind::PlainGit,
    }
}

fn repository_from_publication(
    provider: ProviderKind,
    config: &ForgejoPublicationConfig,
) -> RepositoryRef {
    RepositoryRef {
        forge: forge_kind_for_provider(provider),
        owner: config.owner.clone(),
        name: config.repository.clone(),
        default_branch: BranchName {
            value: config.base_branch.clone(),
        },
    }
}

fn forgejo_adapter_config(
    config: &ForgejoPublicationConfig,
    capabilities: ForgeCapabilities,
) -> ForgejoAdapterConfig {
    ForgejoAdapterConfig {
        api_base_url: config.api_base_url.clone(),
        owner: config.owner.clone(),
        repository: config.repository.clone(),
        base_branch: config.base_branch.clone(),
        head_branch: config.head_branch.clone(),
        token: ForgejoTokenSource::Env {
            name: config.token_env.clone(),
        },
        capabilities,
        max_response_bytes: config.max_response_bytes,
    }
}

fn github_adapter_config(
    config: &ForgejoPublicationConfig,
    capabilities: ForgeCapabilities,
) -> GithubAdapterConfig {
    GithubAdapterConfig {
        api_base_url: config.api_base_url.clone(),
        owner: config.owner.clone(),
        repository: config.repository.clone(),
        base_branch: config.base_branch.clone(),
        head_branch: config.head_branch.clone(),
        token: GithubTokenSource::Env {
            name: config.token_env.clone(),
        },
        capabilities,
        max_response_bytes: config.max_response_bytes,
    }
}

fn gitlab_adapter_config(
    config: &ForgejoPublicationConfig,
    capabilities: ForgeCapabilities,
) -> GitlabAdapterConfig {
    GitlabAdapterConfig {
        api_base_url: config.api_base_url.clone(),
        owner: config.owner.clone(),
        repository: config.repository.clone(),
        base_branch: config.base_branch.clone(),
        head_branch: config.head_branch.clone(),
        token: GitlabTokenSource::Env {
            name: config.token_env.clone(),
        },
        capabilities,
        max_response_bytes: config.max_response_bytes,
    }
}

fn validate_provider_publication_readiness(
    provider: ProviderKind,
    config: &ForgejoPublicationConfig,
    execution_report: &CommandExecutionReport,
) -> Result<()> {
    match provider {
        ProviderKind::Forgejo | ProviderKind::Gitea | ProviderKind::GitHub | ProviderKind::GitLab => {
            validate_remote_head_branch_evidence(config, execution_report)
        }
        ProviderKind::PlainGit => missing_forge_capability("publication.change_request"),
    }
}

fn validate_remote_head_branch_evidence(
    config: &ForgejoPublicationConfig,
    execution_report: &CommandExecutionReport,
) -> Result<()> {
    let Some(commit) = execution_report.prepared_commit.as_ref() else {
        return invalid_policy(
            "publication.pushed_ref",
            "Forgejo/Gitea publication requires prepared commit evidence",
        );
    };
    let Some(push) = commit.pushed_ref.as_ref() else {
        return invalid_policy(
            "publication.pushed_ref",
            "Forgejo/Gitea publication requires pushed-ref evidence from apply --push-remote",
        );
    };
    let expected_ref = format!("refs/heads/{}", commit.branch_name);
    if push.ref_name != expected_ref {
        return invalid_policy(
            "publication.pushed_ref",
            "prepared commit pushed ref must match refs/heads/<prepared-branch>",
        );
    }
    if push.commit_id != commit.commit_id {
        return invalid_policy(
            "publication.pushed_ref",
            "prepared commit pushed-ref commit id must match prepared commit id",
        );
    }
    if config.head_branch != commit.branch_name {
        return invalid_policy(
            "publication.forgejo.head_branch",
            "configured head branch must match prepared pushed branch",
        );
    }
    for draft in &execution_report.change_request_drafts {
        if draft.branch_name != config.head_branch {
            return invalid_policy(
                "publication.forgejo.head_branch",
                "configured head branch must match every prepared draft branch",
            );
        }
        if draft.pushed_ref.as_deref() != Some(push.ref_name.as_str()) {
            return invalid_policy(
                "publication.pushed_ref",
                "every prepared draft must include pushed-ref evidence matching the prepared commit",
            );
        }
        if draft.commit_id.as_deref() != Some(commit.commit_id.as_str()) {
            return invalid_policy(
                "publication.pushed_ref",
                "every prepared draft commit id must match the pushed commit",
            );
        }
    }
    Ok(())
}

struct DryRunForge {
    capabilities: ForgeCapabilities,
}

impl remora_std::ForgeClient for DryRunForge {
    fn capabilities(&self, _repository: &RepositoryRef) -> Result<ForgeCapabilities> {
        Ok(self.capabilities)
    }

    fn open_change_request(
        &self,
        _repository: &RepositoryRef,
        draft: &ChangeRequestDraft,
    ) -> Result<ChangeRequestResult> {
        Ok(ChangeRequestResult {
            id: format!("dry-run:{}", draft.branch_name),
            url: format!("dry-run://remora/change-requests/{}", draft.branch_name),
            is_draft: draft.mode == PublicationMode::DraftChangeRequest,
        })
    }

    fn publish_patch_series(
        &self,
        _repository: &RepositoryRef,
        _branch_name: &str,
        _updates: &[UpdateCandidate],
    ) -> Result<PatchSeriesResult> {
        invalid_policy(
            "publish.dry_run",
            "patch-series publication is not part of dry-run",
        )
    }

    fn post_review_comment(
        &self,
        _repository: &RepositoryRef,
        _comment: &ReviewCommentDraft,
    ) -> Result<ReviewCommentResult> {
        invalid_policy("publish.dry_run", "review comments are not part of dry-run")
    }

    fn submit_review(
        &self,
        _repository: &RepositoryRef,
        _summary: &ReviewSummaryDraft,
    ) -> Result<ReviewSubmissionResult> {
        invalid_policy(
            "publish.dry_run",
            "review submission is not part of dry-run",
        )
    }

    fn publish_review_patch(
        &self,
        _repository: &RepositoryRef,
        _patch: &ReviewPatchDraft,
    ) -> Result<PatchSeriesResult> {
        invalid_policy("publish.dry_run", "review patches are not part of dry-run")
    }
}

fn run_config(args: &[String]) -> Result<String> {
    if args
        .first()
        .is_some_and(|arg| matches!(arg.as_str(), "help" | "--help" | "-h"))
    {
        return Ok(config_help_text());
    }
    if args.first().is_some_and(|arg| arg == "lint") {
        return run_config_lint(rest_args(args)?);
    }
    let options = parse_options(args)?;
    let input_path = require_path(&options, "--input")?;
    let config: OperatorConfig = read_json_file(&input_path)?;
    validate_operator_config(&config)?;
    to_json(&config)
}

fn run_config_lint(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let input_path = require_path(&options, "--input")?;
    let output_path = options.path_value("--output")?;
    let kind = parse_config_lint_kind(require_string(&options, "--kind")?)?;
    let profile = parse_config_lint_profile(options.string_value("--profile"), kind)?;
    match config_lint_report_for_file(kind, profile, &input_path) {
        Ok(report) => {
            if let Some(path) = &output_path {
                write_json_file(path, &report)?;
            }
            to_json(&report)
        }
        Err(boxed) => {
            let (error, report) = *boxed;
            if let Some(path) = &output_path {
                write_json_file(path, &report)?;
            }
            Err(error)
        }
    }
}

fn config_lint_report_for_file(
    kind: ConfigLintKind,
    profile: Option<&str>,
    input_path: &Path,
) -> std::result::Result<ConfigLintReport, Box<(remora_core::Error, ConfigLintReport)>> {
    match lint_config_file(kind, profile, input_path) {
        Ok(()) => Ok(config_lint_report(kind, input_path, "ok", Vec::new())),
        Err(error) => {
            let diagnostics = vec![config_lint_diagnostic_from_error(&error)];
            let report = config_lint_report(kind, input_path, "error", diagnostics);
            Err(Box::new((error, report)))
        }
    }
}

fn config_lint_report(
    kind: ConfigLintKind,
    input_path: &Path,
    status: &str,
    diagnostics: Vec<ConfigLintDiagnostic>,
) -> ConfigLintReport {
    ConfigLintReport {
        command: "config lint".to_owned(),
        mode: "read-only".to_owned(),
        input_path: input_path.display().to_string(),
        kind: kind.as_str().to_owned(),
        status: status.to_owned(),
        diagnostic_count: bounded_u32(diagnostics.len()).unwrap_or(u32::MAX),
        diagnostics,
    }
}

fn config_lint_diagnostic_from_error(error: &remora_core::Error) -> ConfigLintDiagnostic {
    let (field, message) = match error {
        remora_core::Error::InvalidPolicy { field, reason } => (*field, reason.clone()),
        remora_core::Error::InvalidBound { field } => {
            (*field, "bound value must be greater than zero".to_owned())
        }
        remora_core::Error::BoundExceeded { field, actual, max } => (
            *field,
            format!("bound exceeded: actual {actual} is greater than max {max}"),
        ),
        remora_core::Error::CapabilityMismatch { capability } => {
            (*capability, "selected capability is unsupported".to_owned())
        }
    };
    ConfigLintDiagnostic {
        code: config_lint_diagnostic_code(field, &message).to_owned(),
        severity: "error".to_owned(),
        field: field.to_owned(),
        artifact_role: config_lint_artifact_role(field).map(str::to_owned),
        path: extract_backtick_path(&message),
        message,
    }
}

fn config_lint_diagnostic_code(field: &str, message: &str) -> &'static str {
    if message.contains("artifact kind mismatch") {
        "artifact_kind_mismatch"
    } else if message.contains("path unavailable") {
        "artifact_path_unavailable"
    } else if message.contains("expected file") {
        "artifact_path_not_file"
    } else if message.contains("stale Tiger Style policy field") {
        "stale_policy_field"
    } else if message.contains("unsupported") {
        "unsupported_value"
    } else if message.contains("bound exceeded") || field.contains("max_") {
        "bounds_violation"
    } else {
        "validation_error"
    }
}

fn config_lint_artifact_role(field: &str) -> Option<&'static str> {
    if field.contains("extraction_candidates_path") {
        Some("extraction_candidates")
    } else if field.contains("tigerstyle.path") {
        Some("tigerstyle_findings")
    } else if field.contains("external_analysis.report_artifact_path") {
        Some("external_analysis_report_artifact")
    } else if field.contains("external_analysis.report") {
        Some("external_analysis_report")
    } else if field.contains("external_analysis") {
        Some("external_analysis")
    } else if field.contains("scanner_output_path") {
        Some("scanner_output")
    } else if field.contains("fixture_path") {
        Some("tigerstyle_fixture")
    } else if field.contains("repository_root") {
        Some("repository_root")
    } else {
        None
    }
}

fn extract_backtick_path(message: &str) -> Option<String> {
    let (_, rest) = message.split_once('`')?;
    let (path, _) = rest.split_once('`')?;
    if path.is_empty() {
        None
    } else {
        Some(path.to_owned())
    }
}

fn parse_config_lint_kind(value: &str) -> Result<ConfigLintKind> {
    match value {
        "extraction-radar" => Ok(ConfigLintKind::ExtractionRadar),
        "tigerstyle-radar" => Ok(ConfigLintKind::TigerstyleRadar),
        "external-analysis" => Ok(ConfigLintKind::ExternalAnalysis),
        "radar-correlate" => Ok(ConfigLintKind::RadarCorrelate),
        "review-schedule" => Ok(ConfigLintKind::ReviewSchedule),
        "forge-provider" => Ok(ConfigLintKind::ForgeProvider),
        _ => invalid_policy(
            "config_lint.kind",
            format!("unsupported config lint kind `{value}`"),
        ),
    }
}

fn parse_config_lint_profile(profile: Option<&str>, kind: ConfigLintKind) -> Result<Option<&str>> {
    match (kind, profile) {
        (_, None) => Ok(None),
        (ConfigLintKind::ReviewSchedule, Some("dogfood-fixture")) => Ok(Some("dogfood-fixture")),
        (ConfigLintKind::ReviewSchedule, Some(value)) => invalid_policy(
            "config_lint.profile",
            format!("unsupported review-schedule config lint profile `{value}`"),
        ),
        (_, Some(value)) => invalid_policy(
            "config_lint.profile",
            format!("unsupported config lint profile `{value}` for kind `{}`", kind.as_str()),
        ),
    }
}

fn lint_config_file(kind: ConfigLintKind, profile: Option<&str>, input_path: &Path) -> Result<()> {
    match kind {
        ConfigLintKind::ExtractionRadar => {
            let config: ExtractionRadarConfigFile = read_json_file(input_path)?;
            validate_extraction_radar_config(&config)?;
            lint_extraction_radar_artifacts(&config)
        }
        ConfigLintKind::TigerstyleRadar => {
            validate_no_stale_tigerstyle_policy_keys(input_path)?;
            let config: TigerstyleRadarConfigFile = read_json_file(input_path)?;
            validate_tigerstyle_radar_config(&config)?;
            lint_tigerstyle_radar_artifacts(&config)
        }
        ConfigLintKind::ExternalAnalysis => {
            let config: ExternalAnalysisConfigFile = read_json_file(input_path)?;
            validate_external_analysis_config(config.clone())?;
            lint_external_analysis_artifacts(config)
        }
        ConfigLintKind::RadarCorrelate => {
            let config: RadarCorrelateConfigFile = read_json_file(input_path)?;
            validate_radar_correlate_config(config.clone())?;
            lint_radar_correlate_artifacts(config)
        }
        ConfigLintKind::ReviewSchedule => {
            let config: OperatorConfig = read_json_file(input_path)?;
            validate_operator_config(&config)?;
            if profile == Some("dogfood-fixture") {
                validate_dogfood_review_schedule_fixture(&config)?;
            }
            Ok(())
        }
        ConfigLintKind::ForgeProvider => {
            let descriptor: ForgeProviderDescriptor = read_json_file(input_path)?;
            descriptor.validate_capability_matrix()
        }
    }
}

fn validate_dogfood_review_schedule_fixture(config: &OperatorConfig) -> Result<()> {
    if config.publication.enabled
        || config.publication.provider.is_some()
        || config.publication.forgejo.is_some()
        || config.publication.github.is_some()
    {
        return invalid_policy(
            "dogfood_fixture.publication",
            "dogfood fixture must keep publication disabled and unconfigured",
        );
    }
    if !config.schedule.enabled {
        return invalid_policy(
            "dogfood_fixture.schedule.enabled",
            "dogfood fixture requires review schedule to be enabled",
        );
    }
    if config.schedule.max_runs_per_invocation != 1 {
        return invalid_policy(
            "dogfood_fixture.schedule.max_runs_per_invocation",
            "dogfood fixture requires exactly one run per invocation",
        );
    }
    if config.schedule.retention_run_count == 0 || config.schedule.retention_run_count > 8 {
        return invalid_policy(
            "dogfood_fixture.schedule.retention_run_count",
            "dogfood fixture retention must be between 1 and 8 runs",
        );
    }
    if config.schedule.repositories.len() != 1 {
        return invalid_policy(
            "dogfood_fixture.schedule.repositories",
            "dogfood fixture requires exactly one scheduled repository",
        );
    }
    let repository = config
        .schedule
        .repositories
        .first()
        .ok_or(remora_core::Error::InvalidPolicy {
            field: "dogfood_fixture.schedule.repositories",
            reason: "dogfood fixture requires exactly one scheduled repository".to_owned(),
        })?;
    if repository.discover_open_change_requests
        || repository.discovery_limit != 0
        || repository.discovery_base_branch.is_some()
    {
        return invalid_policy(
            "dogfood_fixture.schedule.discovery",
            "dogfood fixture must disable provider discovery and discovery overrides",
        );
    }
    if repository.change_requests.len() != 1 {
        return invalid_policy(
            "dogfood_fixture.schedule.change_requests",
            "dogfood fixture requires exactly one explicit change request",
        );
    }
    let provider_config = scheduled_provider_config(repository)?;
    if provider_config.token_env != "REMORA_GITHUB_TOKEN_NOT_SET" {
        return invalid_policy(
            "dogfood_fixture.schedule.token_env",
            "dogfood fixture must use the non-secret REMORA_GITHUB_TOKEN_NOT_SET sentinel",
        );
    }
    if provider_config.max_response_bytes > 16_384 {
        return invalid_policy(
            "dogfood_fixture.schedule.max_response_bytes",
            "dogfood fixture response bound must not exceed 16384 bytes",
        );
    }
    let reasoning = selected_repository_reasoning_policy(config, repository)?;
    if reasoning.provider.as_deref() != Some(DOGFOOD_EXPECTED_REASONING_PROVIDER) {
        return invalid_policy(
            "dogfood_fixture.reasoning.provider",
            format!(
                "dogfood fixture primary reasoning provider must be {DOGFOOD_EXPECTED_REASONING_PROVIDER}"
            ),
        );
    }
    if reasoning.model.as_deref() != Some(DOGFOOD_EXPECTED_REASONING_MODEL) {
        return invalid_policy(
            "dogfood_fixture.reasoning.model",
            format!(
                "dogfood fixture primary reasoning model must be {DOGFOOD_EXPECTED_REASONING_MODEL}; fallback must not hide primary model drift"
            ),
        );
    }
    if reasoning.fallbacks.as_slice() != [DOGFOOD_EXPECTED_REASONING_FALLBACK] {
        return invalid_policy(
            "dogfood_fixture.reasoning.fallbacks",
            format!(
                "dogfood fixture must keep exactly one fallback: {DOGFOOD_EXPECTED_REASONING_FALLBACK}"
            ),
        );
    }
    Ok(())
}

fn validate_extraction_radar_config(config: &ExtractionRadarConfigFile) -> Result<()> {
    validate_non_empty_cli(
        "extraction_radar.scanner_output_path",
        &config.scanner_output_path,
    )?;
    config
        .bounds
        .unwrap_or_else(ExtractionRadarBounds::conservative_default)
        .validate()?;
    config
        .reasoning_bounds
        .unwrap_or_else(RunBounds::conservative_default)
        .validate()?;
    Ok(())
}

fn validate_tigerstyle_radar_config(config: &TigerstyleRadarConfigFile) -> Result<()> {
    validate_tigerstyle_radar_sample(config)
}

fn validate_external_analysis_config(config: ExternalAnalysisConfigFile) -> Result<()> {
    let artifacts_config = external_analysis_artifacts_config(config)?;
    artifacts_config.bounds.validate()?;
    if artifacts_config.max_artifact_bytes == 0 {
        return invalid_policy(
            "external_analysis.max_artifact_bytes",
            "max artifact bytes must be positive",
        );
    }
    Ok(())
}

fn validate_radar_correlate_config(config: RadarCorrelateConfigFile) -> Result<()> {
    let reasoning_bounds = config
        .reasoning_bounds
        .unwrap_or_else(RunBounds::conservative_default);
    reasoning_bounds.validate()?;
    let artifacts_config = radar_correlation_artifacts_config(config)?;
    artifacts_config.bounds.validate()?;
    artifacts_config.external_analysis_bounds.validate()?;
    if artifacts_config.max_artifact_bytes == 0 {
        return invalid_policy(
            "radar_correlation.max_artifact_bytes",
            "max artifact bytes must be positive",
        );
    }
    if artifacts_config.max_dashboard_candidate_ids == 0 {
        return invalid_policy(
            "radar_correlation.max_dashboard_candidate_ids",
            "max dashboard candidate ids must be positive",
        );
    }
    Ok(())
}

fn lint_extraction_radar_artifacts(config: &ExtractionRadarConfigFile) -> Result<()> {
    let bounds = config
        .bounds
        .unwrap_or_else(ExtractionRadarBounds::conservative_default);
    read_extraction_scanner_report(Path::new(&config.scanner_output_path), bounds)?;
    Ok(())
}

fn lint_tigerstyle_radar_artifacts(config: &TigerstyleRadarConfigFile) -> Result<()> {
    validate_existing_path(
        Path::new(&config.repository_root),
        u64::MAX,
        "tigerstyle_radar.repository_root",
    )?;
    if let Some(fixture_path) = &config.fixture_path {
        let bounds = config
            .bounds
            .unwrap_or_else(TigerstyleRadarBounds::conservative_default);
        let policy = config
            .policy
            .clone()
            .unwrap_or_else(TigerstyleThresholdPolicy::smoke);
        read_tigerstyle_fixture_report(Path::new(fixture_path), policy, bounds)?;
    }
    Ok(())
}

fn lint_external_analysis_artifacts(config: ExternalAnalysisConfigFile) -> Result<()> {
    let artifacts_config = external_analysis_artifacts_config(config)?;
    import_external_analysis_artifacts(&artifacts_config)?;
    Ok(())
}

fn lint_radar_correlate_artifacts(config: RadarCorrelateConfigFile) -> Result<()> {
    let artifacts_config = radar_correlation_artifacts_config(config)?;
    validate_artifact_envelope(
        &artifacts_config.extraction_candidates_path,
        artifacts_config.max_artifact_bytes,
        "radar_correlation.extraction_candidates_path",
        Some("remora.extraction-candidates.v1"),
        Some("extraction-radar"),
    )?;
    for source in &artifacts_config.tigerstyle_findings {
        validate_artifact_envelope(
            &source.path,
            artifacts_config.max_artifact_bytes,
            "radar_correlation.tigerstyle.path",
            Some("remora.tigerstyle-findings.v1"),
            Some("tigerstyle-radar"),
        )?;
    }
    for source in &artifacts_config.external_analysis {
        lint_radar_external_analysis_source(&source.path, &artifacts_config)?;
    }
    Ok(())
}

fn lint_radar_external_analysis_source(
    path: &Path,
    config: &RadarCorrelationArtifactsConfig,
) -> Result<()> {
    match lint_one_external_analysis_artifact(
        path,
        config.max_artifact_bytes,
        config.external_analysis_bounds,
        "radar_correlation.external_analysis.path",
    ) {
        Ok(()) => Ok(()),
        Err(direct_error) => {
            let report_path = PathBuf::from(path);
            let report: ExternalAnalysisArtifactsReport = read_json_file(&report_path)?;
            if report.command != "external-analysis" {
                return Err(direct_error);
            }
            report.input.bounds.validate()?;
            if report.input.artifact_paths.is_empty() {
                return invalid_policy(
                    "radar_correlation.external_analysis.report_artifact_paths",
                    "external-analysis import report lists no artifact paths",
                );
            }
            if report.input.artifact_count != bounded_u32(report.input.artifact_paths.len())? {
                return invalid_policy(
                    "radar_correlation.external_analysis.report_artifact_count",
                    "declared artifact count does not match artifact paths",
                );
            }
            for artifact_path in &report.input.artifact_paths {
                let resolved = resolve_report_artifact_path(path, artifact_path);
                lint_one_external_analysis_artifact(
                    &resolved,
                    config.max_artifact_bytes,
                    config.external_analysis_bounds,
                    "radar_correlation.external_analysis.report_artifact_path",
                )?;
            }
            Ok(())
        }
    }
}

fn lint_one_external_analysis_artifact(
    path: &Path,
    max_bytes: u32,
    bounds: ExternalAnalysisBounds,
    field: &'static str,
) -> Result<()> {
    validate_artifact_envelope(
        path,
        max_bytes,
        field,
        Some("remora.external-analysis.v1"),
        None,
    )?;
    let artifact: ExternalAnalysisArtifact = read_json_file(&PathBuf::from(path))?;
    artifact.validate(bounds)?;
    Ok(())
}

fn validate_artifact_envelope(
    path: &Path,
    max_bytes: u32,
    field: &'static str,
    expected_schema: Option<&str>,
    expected_command: Option<&str>,
) -> Result<()> {
    validate_existing_file(path, u64::from(max_bytes), field)?;
    let value: serde_json::Value = read_json_file(&PathBuf::from(path))?;
    if let Some(schema) = expected_schema {
        let actual = value
            .get("schema_version")
            .and_then(serde_json::Value::as_str);
        if actual != Some(schema) {
            return invalid_policy(
                field,
                format!(
                    "artifact kind mismatch at `{}`: expected schema `{schema}`",
                    path.display()
                ),
            );
        }
    }
    if let Some(command) = expected_command {
        let actual = value.get("command").and_then(serde_json::Value::as_str);
        if actual != Some(command) {
            return invalid_policy(
                field,
                format!(
                    "artifact kind mismatch at `{}`: expected command `{command}`",
                    path.display()
                ),
            );
        }
    }
    Ok(())
}

fn validate_existing_path(path: &Path, max_bytes: u64, field: &'static str) -> Result<()> {
    if path.as_os_str().is_empty() {
        return invalid_policy(field, "path is empty");
    }
    let metadata = fs::metadata(path).map_err(|error| remora_core::Error::InvalidPolicy {
        field,
        reason: format!("path unavailable `{}`: {error}", path.display()),
    })?;
    if metadata.is_file() && metadata.len() > max_bytes {
        return Err(remora_core::Error::BoundExceeded {
            field,
            actual: u32::MAX,
            max: u32::try_from(max_bytes).unwrap_or(u32::MAX),
        });
    }
    Ok(())
}

fn validate_existing_file(path: &Path, max_bytes: u64, field: &'static str) -> Result<()> {
    validate_existing_path(path, max_bytes, field)?;
    let metadata = fs::metadata(path).map_err(|error| remora_core::Error::InvalidPolicy {
        field,
        reason: format!("path unavailable `{}`: {error}", path.display()),
    })?;
    if !metadata.is_file() {
        return invalid_policy(field, format!("expected file `{}`", path.display()));
    }
    Ok(())
}

fn resolve_report_artifact_path(report_path: &Path, artifact_path: &str) -> PathBuf {
    let path = PathBuf::from(artifact_path);
    if path.is_absolute() {
        return path;
    }
    report_path
        .parent()
        .map(|parent| parent.join(&path))
        .unwrap_or(path)
}

fn validate_no_stale_tigerstyle_policy_keys(input_path: &Path) -> Result<()> {
    let raw: serde_json::Value = read_json_file(input_path)?;
    let Some(policy) = raw.get("policy").and_then(serde_json::Value::as_object) else {
        return Ok(());
    };
    for stale_key in ["fail_on_error_count", "fail_on_warning_count"] {
        if policy.contains_key(stale_key) {
            return invalid_policy(
                "tigerstyle_radar.policy",
                format!(
                    "stale Tiger Style policy field `{stale_key}`; use `max_error_findings`, `max_warning_findings`, and `fail_on_tool_failure`"
                ),
            );
        }
    }
    Ok(())
}

fn run_report(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let input_path = require_path(&options, "--plan")?;
    let plan: remora_core::UpdatePlan = read_json_file(&input_path)?;
    let mut details = Vec::with_capacity(plan.groups.len().saturating_add(2));
    details.push(format!(
        "repository={}/{}",
        plan.repository.owner, plan.repository.name
    ));
    details.push(format!("groups={}", plan.groups.len()));
    for group in &plan.groups {
        details.push(format!(
            "branch={} updates={} risk={:?}",
            group.branch_name,
            group.updates.len(),
            group.risk
        ));
    }
    let report = CliReport {
        command: "report".to_owned(),
        status: "ok".to_owned(),
        details,
    };
    to_json(&report)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedOptions<'a> {
    pairs: Vec<(&'a str, &'a str)>,
    flags: Vec<&'a str>,
}

impl ParsedOptions<'_> {
    fn has_flag(&self, name: &str) -> bool {
        self.flags.contains(&name)
    }

    fn has_any_flag(&self, names: &[&str]) -> bool {
        names.iter().any(|name| self.has_flag(name))
    }

    fn has_pair(&self, name: &str) -> bool {
        self.pairs.iter().any(|(key, _value)| *key == name)
    }

    fn path_value(&self, name: &'static str) -> Result<Option<PathBuf>> {
        let Some(value) = self.string_value(name) else {
            return Ok(None);
        };
        if value.is_empty() {
            return invalid_policy(name, "path value must not be empty");
        }
        Ok(Some(PathBuf::from(value)))
    }

    fn u32_value(&self, name: &'static str) -> Result<Option<u32>> {
        let Some(value) = self.string_value(name) else {
            return Ok(None);
        };
        match value.parse::<u32>() {
            Ok(parsed) if parsed > 0 => Ok(Some(parsed)),
            Ok(_) => invalid_policy(name, "numeric value must be positive"),
            Err(error) => invalid_policy(name, format!("invalid numeric value: {error}")),
        }
    }

    fn u64_value(&self, name: &'static str) -> Result<Option<u64>> {
        let Some(value) = self.string_value(name) else {
            return Ok(None);
        };
        match value.parse::<u64>() {
            Ok(parsed) if parsed > 0 => Ok(Some(parsed)),
            Ok(_) => invalid_policy(name, "numeric value must be positive"),
            Err(error) => invalid_policy(name, format!("invalid numeric value: {error}")),
        }
    }

    fn string_value(&self, name: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find_map(|(key, value)| if *key == name { Some(*value) } else { None })
    }
}

fn parse_options(args: &[String]) -> Result<ParsedOptions<'_>> {
    validate_arg_count(args)?;
    let mut pairs = Vec::new();
    let mut flags = Vec::new();
    let mut index = 0usize;
    while index < args.len() {
        let Some(arg) = args.get(index).map(String::as_str) else {
            return invalid_policy("argument", "missing option");
        };
        if !arg.starts_with("--") {
            return invalid_policy("argument", format!("expected option, got `{arg}`"));
        }
        let next_index = index.saturating_add(1);
        let has_value = next_index < args.len()
            && args
                .get(next_index)
                .is_some_and(|value| !value.starts_with("--"));
        if has_value {
            let Some(value) = args.get(next_index).map(String::as_str) else {
                return invalid_policy("argument", "missing option value");
            };
            pairs.push((arg, value));
            index = index.saturating_add(2);
        } else {
            flags.push(arg);
            index = index.saturating_add(1);
        }
    }
    Ok(ParsedOptions { pairs, flags })
}

fn read_json_file<T>(path: &Path) -> Result<T>
where
    T: for<'de> Deserialize<'de>,
{
    let metadata = fs::metadata(path).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "input_file",
        reason: error.to_string(),
    })?;
    if metadata.len() > MAX_INPUT_FILE_BYTES {
        return Err(remora_core::Error::BoundExceeded {
            field: "input_file_bytes",
            actual: u32::MAX,
            max: u32::try_from(MAX_INPUT_FILE_BYTES).unwrap_or(u32::MAX),
        });
    }
    let content =
        fs::read_to_string(path).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "input_file",
            reason: error.to_string(),
        })?;
    serde_json::from_str(&content).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "input_json",
        reason: error.to_string(),
    })
}

fn write_json_file<T>(path: &Path, value: &T) -> Result<()>
where
    T: Serialize,
{
    let content = to_json(value)?;
    write_bounded_text_file(path, "output_file", &content)
}

fn write_bounded_text_file(path: &Path, field: &'static str, content: &str) -> Result<()> {
    if content.len() > MAX_OUTPUT_FILE_BYTES {
        return Err(remora_core::Error::BoundExceeded {
            field: "output_file_bytes",
            actual: u32::try_from(content.len()).unwrap_or(u32::MAX),
            max: u32::try_from(MAX_OUTPUT_FILE_BYTES).unwrap_or(u32::MAX),
        });
    }
    fs::write(path, content).map_err(|error| remora_core::Error::InvalidPolicy {
        field,
        reason: error.to_string(),
    })
}

fn rest_args(args: &[String]) -> Result<&[String]> {
    args.get(1..).ok_or(remora_core::Error::InvalidPolicy {
        field: "argument",
        reason: "missing command arguments".to_owned(),
    })
}

fn require_path(options: &ParsedOptions<'_>, name: &'static str) -> Result<PathBuf> {
    match options.path_value(name)? {
        Some(path) => Ok(path),
        None => invalid_policy(name, "required path option is missing"),
    }
}

fn require_string<'a>(options: &'a ParsedOptions<'_>, name: &'static str) -> Result<&'a str> {
    match options.string_value(name) {
        Some(value) if !value.is_empty() => Ok(value),
        Some(_) => invalid_policy(name, "required string option must not be empty"),
        None => invalid_policy(name, "required string option is missing"),
    }
}

fn read_optional_operator_config(options: &ParsedOptions<'_>) -> Result<Option<OperatorConfig>> {
    let Some(path) = options.path_value("--config")? else {
        return Ok(None);
    };
    let config: OperatorConfig = read_json_file(&path)?;
    validate_operator_config(&config)?;
    Ok(Some(config))
}

fn validate_operator_config(config: &OperatorConfig) -> Result<()> {
    let authority = config.contract_authority.as_ref().ok_or_else(|| remora_core::Error::InvalidPolicy {
        field: "operator_config.contract_authority",
        reason: "operator config must declare Nickel-only contract authority".to_owned(),
    })?;
    validate_nickel_only_contract_authority("operator_config.contract_authority", authority)?;
    config.bounds.validate()?;
    config
        .update_policy
        .validate_against_capabilities(config.forge_capabilities)?;
    if config.update_policy.required_checks.is_empty() {
        return invalid_policy(
            "required_checks",
            "at least one verification command is required",
        );
    }
    validate_provider_publication_policy(&config.publication)?;
    validate_reasoning_operator_policy(
        config.bounds,
        &config.reasoning_profiles,
        "reasoning",
        &config.reasoning,
    )?;
    for (profile_name, policy) in &config.reasoning_profiles {
        validate_reasoning_operator_policy(
            config.bounds,
            &config.reasoning_profiles,
            "reasoning_profiles",
            policy,
        )?;
        if policy.fallbacks.iter().any(|fallback| fallback == profile_name) {
            return invalid_policy(
                "reasoning_profiles",
                format!("reasoning profile `{profile_name}` must not fall back to itself"),
            );
        }
    }
    if config.review.tone.is_empty() {
        return invalid_policy("review.tone", "review tone must not be empty");
    }
    if config.review.min_confidence_to_comment > 100 {
        return invalid_policy(
            "review.min_confidence_to_comment",
            "confidence threshold must be between 0 and 100",
        );
    }
    if config.grouping.max_updates_per_change_request == 0 {
        return invalid_policy(
            "grouping.max_updates_per_change_request",
            "max updates per change request must be positive",
        );
    }
    if config.grouping.max_updates_per_change_request > config.bounds.max_update_batch_size {
        return invalid_policy(
            "grouping.max_updates_per_change_request",
            "grouping limit must not exceed max_update_batch_size",
        );
    }
    if config.grouping.separate_security_updates != config.update_policy.isolate_security_updates {
        return invalid_policy(
            "grouping.separate_security_updates",
            "grouping and update policy must agree on security update isolation",
        );
    }
    validate_review_schedule_policy(config)?;
    Ok(())
}

fn validate_reasoning_operator_policy(
    bounds: RunBounds,
    profiles: &BTreeMap<String, ReasoningOperatorPolicy>,
    field: &'static str,
    policy: &ReasoningOperatorPolicy,
) -> Result<()> {
    let _ = reasoning_cli_config_from_policy(bounds, profiles, policy).map_err(|error| {
        remora_core::Error::InvalidPolicy {
            field,
            reason: error.to_string(),
        }
    })?;
    Ok(())
}

fn reasoning_cli_config_from_policy(
    bounds: RunBounds,
    profiles: &BTreeMap<String, ReasoningOperatorPolicy>,
    policy: &ReasoningOperatorPolicy,
) -> Result<ReasoningCliConfig> {
    let mut config = ReasoningCliConfig::default_for_bounds(bounds);
    apply_reasoning_operator_policy(&mut config, profiles, policy)?;
    config.validate()?;
    Ok(config)
}

fn apply_reasoning_operator_policy(
    config: &mut ReasoningCliConfig,
    profiles: &BTreeMap<String, ReasoningOperatorPolicy>,
    policy: &ReasoningOperatorPolicy,
) -> Result<()> {
    config.binary = policy.binary.clone();
    config.command_template = ReasoningCliProfile::parse(&policy.cli)?.command_template();
    config.model = policy.model.clone();
    config.provider = policy.provider.clone();
    config.toolsets = policy.toolsets.clone();
    if let Some(timeout_secs) = policy.timeout_secs {
        config.timeout_secs = timeout_secs;
    }
    if let Some(max_stdout_bytes) = policy.max_stdout_bytes {
        config.max_stdout_bytes = max_stdout_bytes;
    }
    if let Some(max_stderr_bytes) = policy.max_stderr_bytes {
        config.max_stderr_bytes = max_stderr_bytes;
    }
    config.env_vars = policy
        .env_vars
        .iter()
        .map(|env_var| ReasoningEnvVar {
            name: env_var.name.clone(),
            value: env_var.value.clone(),
        })
        .collect();
    config.isolated_home = policy.isolated_home;
    config.fallback_configs = policy
        .fallbacks
        .iter()
        .map(|profile| reasoning_fallback_config(profile, profiles, config))
        .collect::<Result<Vec<_>>>()?;
    Ok(())
}

fn reasoning_fallback_config(
    profile: &str,
    profiles: &BTreeMap<String, ReasoningOperatorPolicy>,
    primary: &ReasoningCliConfig,
) -> Result<ReasoningCliConfig> {
    if let Some(policy) = profiles.get(profile) {
        let mut fallback = primary.clone();
        apply_reasoning_operator_policy(&mut fallback, &BTreeMap::new(), policy)?;
        fallback.fallback_configs = Vec::new();
        fallback.validate()?;
        return Ok(fallback);
    }
    match profile {
        "qwen36-local" => {
            let mut fallback = primary.clone();
            fallback.binary = String::from("../clankers/target/debug/clankers");
            fallback.command_template = ReasoningCliProfile::parse("clankers")?.command_template();
            fallback.model = Some(String::from("user.Qwen3.6-35B-A3B"));
            fallback.provider = None;
            fallback.toolsets = Some(String::from("none"));
            fallback.env_vars = vec![ReasoningEnvVar {
                name: String::from("OLLAMA_HOST"),
                value: String::from("http://192.0.2.10:13305"),
            }];
            fallback.isolated_home = true;
            fallback.fallback_configs = Vec::new();
            Ok(fallback)
        }
        _ => invalid_policy(
            "reasoning.fallbacks",
            format!("unsupported reasoning fallback profile `{profile}`"),
        ),
    }
}

fn validate_review_schedule_policy(config: &OperatorConfig) -> Result<()> {
    if !config.schedule.enabled {
        if !config.schedule.repositories.is_empty() {
            return invalid_policy(
                "schedule.repositories",
                "disabled review schedule must not include repositories",
            );
        }
        return Ok(());
    }
    if config.schedule.max_runs_per_invocation == 0 {
        return invalid_policy(
            "schedule.max_runs_per_invocation",
            "max runs per invocation must be positive",
        );
    }
    if config.schedule.max_runs_per_invocation > config.bounds.max_queued_change_requests {
        return invalid_policy(
            "schedule.max_runs_per_invocation",
            "max runs per invocation must not exceed max_queued_change_requests",
        );
    }
    validate_review_schedule_fail_on_policy(
        "schedule.summary_fail_on",
        &config.schedule.summary_fail_on,
    )?;
    if config.schedule.repositories.is_empty() {
        return invalid_policy(
            "schedule.repositories",
            "enabled review schedule requires at least one repository",
        );
    }
    if config.schedule.repositories.len() > config.bounds.max_repositories as usize {
        return Err(remora_core::Error::BoundExceeded {
            field: "schedule.repositories",
            actual: bounded_u32(config.schedule.repositories.len())?,
            max: config.bounds.max_repositories,
        });
    }
    for repository in &config.schedule.repositories {
        let provider_config = scheduled_provider_config(repository)?;
        if let Some(reasoning) = repository.reasoning.as_ref() {
            validate_reasoning_operator_policy(
                config.bounds,
                &config.reasoning_profiles,
                "schedule.repositories.reasoning",
                reasoning,
            )?;
        }
        let _ = selected_repository_reasoning_policy(config, repository)?;
        validate_review_schedule_fail_on_policy(
            "schedule.repositories.summary_fail_on",
            &repository.summary_fail_on,
        )?;
        match repository.provider {
            ProviderKind::Forgejo | ProviderKind::Gitea => {
                if repository.github.is_some() {
                    return invalid_policy(
                        "schedule.repositories.github",
                        "Forgejo/Gitea schedule entries must not include GitHub config",
                    );
                }
                validate_provider_publication_config("publication.forgejo", provider_config)?;
            }
            ProviderKind::GitHub => {
                if repository.forgejo.is_some() || repository.gitlab.is_some() {
                    return invalid_policy(
                        "schedule.repositories.forgejo",
                        "GitHub schedule entries must not include Forgejo/GitLab config",
                    );
                }
                validate_provider_publication_config("publication.github", provider_config)?;
            }
            ProviderKind::GitLab => {
                if repository.forgejo.is_some() || repository.github.is_some() {
                    return invalid_policy(
                        "schedule.repositories.gitlab",
                        "GitLab schedule entries must not include Forgejo/GitHub config",
                    );
                }
                validate_provider_publication_config("publication.gitlab", provider_config)?;
            }
            ProviderKind::PlainGit => {
                return missing_forge_capability("schedule.repositories.plain_git");
            }
        }
        if repository.change_requests.is_empty() && !repository.discover_open_change_requests {
            return invalid_policy(
                "schedule.change_requests",
                "scheduled repository requires at least one change request or enabled open-change-request discovery",
            );
        }
        if repository.discover_open_change_requests {
            if repository.discovery_limit == 0 {
                return invalid_policy(
                    "schedule.discovery_limit",
                    "enabled discovery requires a positive discovery limit",
                );
            }
            if repository.discovery_limit > config.bounds.max_queued_change_requests {
                return invalid_policy(
                    "schedule.discovery_limit",
                    "discovery limit must not exceed max_queued_change_requests",
                );
            }
            if let Some(base_branch) = repository.discovery_base_branch.as_ref() {
                validate_non_empty_cli("schedule.discovery_base_branch", base_branch)?;
            }
        } else if repository.discovery_limit != 0 || repository.discovery_base_branch.is_some() {
            return invalid_policy(
                "schedule.discovery",
                "disabled discovery must not include discovery limit or base branch override",
            );
        }
    }
    Ok(())
}

fn validate_review_schedule_fail_on_policy(
    field: &'static str,
    raw_selectors: &[String],
) -> Result<()> {
    let mut selectors = Vec::new();
    for raw_selector in raw_selectors {
        push_review_schedule_fail_on_selector(&mut selectors, field, raw_selector)?;
    }
    Ok(())
}

fn validate_provider_publication_policy(policy: &ProviderPublicationPolicy) -> Result<()> {
    if !policy.enabled {
        if policy.provider.is_some()
            || policy.forgejo.is_some()
            || policy.github.is_some()
            || policy.gitlab.is_some()
        {
            return invalid_policy(
                "publication",
                "disabled publication must not include provider configuration",
            );
        }
        return Ok(());
    }

    let Some(provider) = policy.provider else {
        return invalid_policy(
            "publication.provider",
            "enabled publication requires a provider",
        );
    };
    match provider {
        ProviderKind::Forgejo | ProviderKind::Gitea => {
            let config = require_provider_config(policy, provider)?;
            validate_provider_publication_config("publication.forgejo", config)
        }
        ProviderKind::GitHub => {
            let config = require_provider_config(policy, provider)?;
            validate_provider_publication_config("publication.github", config)
        }
        ProviderKind::GitLab => {
            let config = require_provider_config(policy, provider)?;
            validate_provider_publication_config("publication.gitlab", config)
        }
        ProviderKind::PlainGit => {
            if policy.forgejo.is_some() || policy.github.is_some() || policy.gitlab.is_some() {
                return invalid_policy(
                    "publication.plain_git",
                    "plain Git publication must not include forge provider configuration",
                );
            }
            missing_forge_capability("publication.change_request")
        }
    }
}

fn validate_provider_publication_config(
    field_prefix: &'static str,
    config: &ForgejoPublicationConfig,
) -> Result<()> {
    validate_non_empty_cli(api_base_url_field(field_prefix), &config.api_base_url)?;
    if !config.api_base_url.starts_with("https://") {
        return invalid_policy(
            api_base_url_field(field_prefix),
            "API base URL must start with https://",
        );
    }
    if config.api_base_url.contains('?') || config.api_base_url.contains('#') {
        return invalid_policy(
            api_base_url_field(field_prefix),
            "API base URL must not include query or fragment",
        );
    }
    validate_url_segment_cli(owner_field(field_prefix), &config.owner)?;
    validate_url_segment_cli(repository_field(field_prefix), &config.repository)?;
    validate_non_empty_cli(base_branch_field(field_prefix), &config.base_branch)?;
    validate_non_empty_cli(head_branch_field(field_prefix), &config.head_branch)?;
    validate_non_empty_cli(token_env_field(field_prefix), &config.token_env)?;
    if config.max_response_bytes == 0 {
        return invalid_policy(
            max_response_bytes_field(field_prefix),
            "max response bytes must be positive",
        );
    }
    Ok(())
}

fn api_base_url_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.api_base_url",
        _ => "publication.forgejo.api_base_url",
    }
}

fn owner_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.owner",
        _ => "publication.forgejo.owner",
    }
}

fn repository_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.repository",
        _ => "publication.forgejo.repository",
    }
}

fn base_branch_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.base_branch",
        _ => "publication.forgejo.base_branch",
    }
}

fn head_branch_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.head_branch",
        _ => "publication.forgejo.head_branch",
    }
}

fn token_env_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.token_env",
        _ => "publication.forgejo.token_env",
    }
}

fn max_response_bytes_field(prefix: &'static str) -> &'static str {
    match prefix {
        "publication.github" => "publication.github.max_response_bytes",
        _ => "publication.forgejo.max_response_bytes",
    }
}

fn validate_url_segment_cli(field: &'static str, value: &str) -> Result<()> {
    validate_non_empty_cli(field, value)?;
    if value.contains('/') || value.contains('?') || value.contains('#') {
        return invalid_policy(field, "must be a single URL path segment");
    }
    Ok(())
}

fn validate_non_empty_cli(field: &'static str, value: &str) -> Result<()> {
    if value.trim() != value || value.is_empty() {
        return invalid_policy(field, "must be non-empty without surrounding whitespace");
    }
    Ok(())
}

fn default_update_policy() -> UpdatePolicy {
    UpdatePolicy {
        publication_mode: PublicationMode::PatchSeries,
        require_hermes_for_major: true,
        isolate_security_updates: true,
        required_checks: vec![CheckCommand {
            command: "cargo check --workspace --all-targets".to_owned(),
        }],
    }
}

fn default_forge_capabilities() -> ForgeCapabilities {
    ForgeCapabilities::plain_git()
}

pub fn default_repository() -> RepositoryRef {
    RepositoryRef {
        forge: ForgeKind::PlainGit,
        owner: "local".to_owned(),
        name: "repository".to_owned(),
        default_branch: BranchName {
            value: "main".to_owned(),
        },
    }
}

fn validate_arg_count(args: &[String]) -> Result<()> {
    if args.len() > MAX_CLI_ARGS {
        return Err(remora_core::Error::BoundExceeded {
            field: "cli_args",
            actual: bounded_u32(args.len())?,
            max: u32::try_from(MAX_CLI_ARGS).unwrap_or(u32::MAX),
        });
    }
    Ok(())
}

fn bounded_u32(value: usize) -> Result<u32> {
    u32::try_from(value).map_err(|_error| remora_core::Error::BoundExceeded {
        field: "usize_to_u32",
        actual: u32::MAX,
        max: u32::MAX,
    })
}

fn checked_add_u32(left: u32, right: u32) -> Result<u32> {
    left.checked_add(right)
        .ok_or(remora_core::Error::BoundExceeded {
            field: "u32_add",
            actual: u32::MAX,
            max: u32::MAX,
        })
}

fn to_json<T>(value: &T) -> Result<String>
where
    T: Serialize,
{
    serde_json::to_string_pretty(value).map_err(|error| remora_core::Error::InvalidPolicy {
        field: "json_output",
        reason: error.to_string(),
    })
}

fn invalid_policy<T>(field: &'static str, reason: impl Into<String>) -> Result<T> {
    Err(remora_core::Error::InvalidPolicy {
        field,
        reason: reason.into(),
    })
}

fn version_text() -> String {
    format!("remora {}", env!("CARGO_PKG_VERSION"))
}

fn pipeline_help_text() -> String {
    "remora pipeline commands:\n  pipeline sample --output-dir <dir> [--run]\n  pipeline contracts\n  pipeline lint --manifest <pipeline-manifest.json> [--output <report.json>]\n  pipeline run --manifest <pipeline-manifest.json> [--resume] [--output <report.json>] [--junit-output <report.xml>] [--sarif-output <report.sarif>]\n  pipeline summarize --input <pipeline-run-report.json> [--format <text|json>] [--output <summary>]\n  pipeline sarif --input <pipeline-run-report.json> [--output <report.sarif>]"
        .to_owned()
}

fn config_help_text() -> String {
    "remora config commands:\n  config --input <operator-config.json>\n  config lint --input <config.json> --kind <extraction-radar|tigerstyle-radar|external-analysis|radar-correlate|review-schedule> [--profile <dogfood-fixture>] [--output <report.json>]"
        .to_owned()
}

fn help_text() -> String {
    "remora commands:\n  scan --root <path> [--max-depth N] [--max-manifests N] [--cargo-update-candidates] [--max-update-candidates N]\n  plan --input <plan-input.json> [--config <operator-config.json>]\n  plan-from-scan --scan <scan-report.json> [--max-selected-candidates N] [--skip-major-risk-review] [--config <operator-config.json>]\n  apply --plan <plan.json> (--dry-run | --execute) [--root <path>] [--isolated-worktree <path>] [--base-ref <ref>] [--keep-worktree] [--push-remote <remote>]\n  publish --execution-report <apply-output.json> --config <operator-config.json> (--dry-run | --execute)\n  orchestrate --plan-input <plan-input.json> --config <operator-config.json> --state-dir <dir> --root <path> (--dry-run | --execute) [--scan-root <path>] [--isolated-worktree <path>] [--base-ref <ref>] [--keep-worktree] [--push-remote <remote>] [--reasoning-dry-run | --reasoning-execute] [--publish-dry-run | --publish-execute]\n  review-fetch --config <operator-config.json> --change-request <id> [--output <review-input.json>] [--observed-at-unix-ms <ms>]\n  review-orchestrate --config <operator-config.json> --state-dir <dir> (--input <review-input.json> | --change-request <id>) [--observed-at-unix-ms <ms>] [--reasoning-dry-run | --reasoning-execute] [--publish-dry-run | --publish-execute]\n  review-product-template\n  review-product-report --state-dir <dir> [--review-state-dir <dir>]\n  review-product summarize --state-dir <dir>\n  extraction-radar --config <extraction-radar-config.json> --state-dir <dir> [--reasoning-dry-run | --reasoning-execute]\n  tigerstyle-radar --config <tigerstyle-radar-config.json> --state-dir <dir> [--reasoning-dry-run | --reasoning-execute]\n  tigerstyle-radar sample --repository-root <path> [--fixture-path <tigerstyle-report.json>] [--profile <Smoke|BoundaryFirst|InventoryOnly|HardGate>] [--max-error-findings N] [--max-warning-findings N] [--fail-on-tool-failure] [--output <tigerstyle-radar-config.json>]\n  radar-correlate --config <radar-correlation-config.json> --state-dir <dir>\n  radar-correlate sample --extraction-candidates <extraction-candidates.json> --tigerstyle-findings <tigerstyle-findings.json> [--tigerstyle-repository-id <id>] [--external-analysis <artifact-or-report.json>] [--output <radar-correlation-config.json>]\n  radar-demo --output-dir <dir> [--run]\n  pipeline sample --output-dir <dir> [--run]\n  pipeline contracts\n  pipeline lint --manifest <pipeline-manifest.json> [--output <report.json>]\n  pipeline run --manifest <pipeline-manifest.json> [--output <report.json>] [--resume] [--junit-output <report.xml>]\n  pipeline summarize --input <pipeline-run-report.json> [--format json|text] [--output <summary>]\n  pipeline sarif --input <config-lint|pipeline-lint|pipeline-run-report.json> [--output <report.sarif>]\n  external-analysis --config <external-analysis-config.json> --state-dir <dir>\n  external-analysis wrap-vericoder --trajectory <record.json> --trajectory-digest sha256:<digest> --repository-id <id> --output <artifact.json> [--selected-text-digest sha256:<digest>]\n  config lint --kind <extraction-radar|tigerstyle-radar|external-analysis|radar-correlate> --input <config.json> [--output <report.json>]\n  review-schedule --config <operator-config.json> --state-dir <dir> (--dry-run | --execute) [--observed-at-unix-ms <ms>] [--reasoning-dry-run | --reasoning-execute] [--publish-dry-run | --publish-execute]\n  review-schedule summarize --state-dir <dir> [--config <operator-config.json>] [--format json|text] [--fail-on <selector>[,<selector>...]]\n  review-schedule status --state-dir <dir> [--config <operator-config.json>] [--format json|text] [--fail-on <selector>[,<selector>...]]\n  review --input <review-input.json> (--dry-run | --reasoning-dry-run | --reasoning-execute | --publish-dry-run | --publish-execute) [--config <operator-config.json>]\n  hermes --request <reasoning-request.json> [--config <operator-config.json>] (--dry-run | --execute) [--binary <path>] [--cli hermes|clankers] [--model <model>] [--provider <provider>] [--toolsets <toolsets>]  # bounded reasoning shell; default CLI is clankers\n  config --input <operator-config.json>\n  report --plan <plan.json>"
        .to_owned()
}
