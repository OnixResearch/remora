    #[test]
    fn tile_clankers_operator_example_keeps_self_proving_receipt_fields() {
        let example = include_str!("../../docs/examples/tile-clankers-review-schedule.md");
        for required in [
            "--reasoning-execute",
            "reasoning_primary_attempt_count",
            "reasoning_fallback_attempt_count",
            "reasoning_accepted_primary_count",
            "reasoning_accepted_fallback_count",
            "operator_status.missing_receipts = false",
            "operator-stint-write-report.json",
        ] {
            assert!(
                example.contains(required),
                "missing Tile Clankers operator-doc proof marker: {required}"
            );
        }
        assert!(
            !example.contains("inspect-remora-dogfood"),
            "operator docs should rely on native self-proof fields, not ad hoc inspectors"
        );
    }

    #[test]
    fn config_lint_accepts_review_schedule_dogfood_fixture_profile() -> Result<()> {
        let config_path = write_temp_json(
            "remora-cli-review-schedule-dogfood-fixture-config.json",
            &dogfood_fixture_config(),
        )?;

        let output = run_cli(&string_args(&[
            "config",
            "lint",
            "--kind",
            "review-schedule",
            "--profile",
            "dogfood-fixture",
            "--input",
            &config_path.display().to_string(),
        ]))?;

        let report: ConfigLintReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.config_lint_report",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.command, "config lint");
        assert_eq!(report.kind, "review-schedule");
        assert_eq!(report.status, "ok");
        assert_eq!(report.diagnostic_count, 0);
        assert!(report.diagnostics.is_empty());
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    #[test]
    fn config_lint_rejects_unsafe_review_schedule_dogfood_fixture_profile() -> Result<()> {
        let mut multiple_runs = dogfood_fixture_config();
        multiple_runs.schedule.max_runs_per_invocation = 2;

        let mut publication_enabled = dogfood_fixture_config();
        publication_enabled.publication.enabled = true;

        let mut discovery_enabled = dogfood_fixture_config();
        if let Some(repository) = discovery_enabled.schedule.repositories.first_mut() {
            repository.discover_open_change_requests = true;
            repository.discovery_limit = 1;
        }

        let mut real_token_env = dogfood_fixture_config();
        if let Some(repository) = real_token_env.schedule.repositories.first_mut()
            && let Some(github) = repository.github.as_mut()
        {
            github.token_env = "GITHUB_TOKEN".to_owned();
        }

        let mut unsupported_codex_model = dogfood_fixture_config();
        unsupported_codex_model.reasoning.model = Some("openai-codex/gpt-5.5-codex".to_owned());

        let mut unproven_codex_model = dogfood_fixture_config();
        unproven_codex_model.reasoning.model = Some("openai-codex/gpt-5.5".to_owned());

        let mut missing_fallback = dogfood_fixture_config();
        missing_fallback.reasoning.fallbacks = Vec::new();

        let mut multiple_repositories = dogfood_fixture_config();
        let repository = multiple_repositories
            .schedule
            .repositories
            .first()
            .ok_or(remora_core::Error::InvalidPolicy {
                field: "test.dogfood_fixture_repository",
                reason: "expected sample schedule repository".to_owned(),
            })?
            .clone();
        multiple_repositories.schedule.repositories.push(repository);

        let mut unsupported_provider_shape = dogfood_fixture_config();
        if let Some(repository) = unsupported_provider_shape.schedule.repositories.first_mut() {
            repository.github = None;
        }

        for (name, config, expected_field) in [
            (
                "multiple-runs",
                multiple_runs,
                "dogfood_fixture.schedule.max_runs_per_invocation",
            ),
            (
                "publication-enabled",
                publication_enabled,
                "publication.provider",
            ),
            (
                "discovery-enabled",
                discovery_enabled,
                "dogfood_fixture.schedule.discovery",
            ),
            (
                "real-token-env",
                real_token_env,
                "dogfood_fixture.schedule.token_env",
            ),
            (
                "unsupported-codex-model",
                unsupported_codex_model,
                "dogfood_fixture.reasoning.model",
            ),
            (
                "unproven-codex-model",
                unproven_codex_model,
                "dogfood_fixture.reasoning.model",
            ),
            (
                "missing-fallback",
                missing_fallback,
                "dogfood_fixture.reasoning.fallbacks",
            ),
            (
                "multiple-repositories",
                multiple_repositories,
                "dogfood_fixture.schedule.repositories",
            ),
            (
                "unsupported-provider-shape",
                unsupported_provider_shape,
                "schedule.repositories.github",
            ),
        ] {
            let config_path = write_temp_json(
                &format!("remora-cli-review-schedule-dogfood-fixture-{name}.json"),
                &config,
            )?;
            let report_path = test_temp_path(&format!(
                "remora-cli-review-schedule-dogfood-fixture-{name}-lint-report.json"
            ));

            let lint_result = run_cli(&string_args(&[
                "config",
                "lint",
                "--kind",
                "review-schedule",
                "--profile",
                "dogfood-fixture",
                "--input",
                &config_path.display().to_string(),
                "--output",
                &report_path.display().to_string(),
            ]));

            let Err(_) = lint_result else {
                return invalid_policy(
                    "test.dogfood_fixture_lint",
                    format!("unsafe dogfood review-schedule fixture `{name}` unexpectedly passed"),
                );
            };
            let report: ConfigLintReport = read_json_file(&report_path)?;
            assert_eq!(report.status, "error", "case {name}");
            assert_eq!(report.diagnostic_count, 1, "case {name}");
            let diagnostic = report.diagnostics.first().ok_or_else(|| {
                remora_core::Error::InvalidPolicy {
                    field: "test.dogfood_fixture_lint_diagnostic",
                    reason: format!("expected dogfood fixture diagnostic for {name}"),
                }
            })?;
            assert_eq!(diagnostic.field, expected_field, "case {name}");
            assert!(
                matches!(diagnostic.code.as_str(), "bounds_violation" | "validation_error"),
                "case {name}: unexpected diagnostic code {}",
                diagnostic.code
            );
            let _ = fs::remove_file(&config_path);
            let _ = fs::remove_file(&report_path);
        }
        Ok(())
    }

    fn dogfood_fixture_config() -> OperatorConfig {
        let mut config = sample_schedule_config();
        config.reasoning.cli = "clankers".to_owned();
        config.reasoning.binary = "../clankers/target/debug/clankers".to_owned();
        config.reasoning.provider = Some(DOGFOOD_EXPECTED_REASONING_PROVIDER.to_owned());
        config.reasoning.model = Some(DOGFOOD_EXPECTED_REASONING_MODEL.to_owned());
        config.reasoning.toolsets = Some("terminal,file".to_owned());
        config.reasoning.fallbacks = vec![DOGFOOD_EXPECTED_REASONING_FALLBACK.to_owned()];
        config.schedule.summary_fail_on = Vec::new();
        if let Some(repository) = config.schedule.repositories.first_mut() {
            repository.change_requests = vec!["dogfood-1".to_owned()];
            if let Some(github) = repository.github.as_mut() {
                github.owner = "local".to_owned();
                github.repository = "remora".to_owned();
                github.head_branch = "remora/dogfood".to_owned();
            }
        }
        config
    }

    #[test]
    fn operator_stint_dry_run_writes_bounded_artifacts_without_input_leak() -> Result<()> {
        let state_dir = test_temp_path("remora-cli-operator-stint-state");
        let input_path = test_temp_path("remora-cli-operator-stint-secret-token-input.json");
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&input_path);
        let stint = sample_operator_stint(DirtyState::Clean, BudgetDecision::Continue);
        fs::write(&input_path, to_json(&stint)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.input",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "operator-stint",
            "--input",
            &input_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--dry-run",
        ]))?;

        assert!(state_dir.join(OPERATOR_STINT_FILE).is_file());
        assert!(state_dir.join(REPO_RESUME_FILE).is_file());
        assert!(state_dir.join(VERIFICATION_RECEIPTS_FILE).is_file());
        assert!(state_dir.join(DELEGATION_RECEIPTS_FILE).is_file());
        assert!(state_dir.join(POST_RUN_REVIEW_FILE).is_file());
        assert!(!output.contains("secret-token-input"));
        let persisted =
            fs::read_to_string(state_dir.join(OPERATOR_STINT_FILE)).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.persisted_stint",
                    reason: error.to_string(),
                }
            })?;
        assert!(!persisted.contains("secret-token-input"));
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&input_path);
        Ok(())
    }

    #[test]
    fn operator_stint_sample_generates_valid_input_and_output_file() -> Result<()> {
        let state_dir = test_temp_path("remora-cli-operator-stint-sample-state");
        let sample_path = test_temp_path("remora-cli-operator-stint-sample.json");
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&sample_path);

        let report_output = run_cli(&string_args(&[
            "operator-stint",
            "sample",
            "--owner",
            "brittonr",
            "--repo-name",
            "remora",
            "--branch",
            "main",
            "--head-ref",
            "abc123",
            "--objective",
            "dogfood sample generation",
            "--pushed-remote",
            "origin",
            "--pushed-ref",
            "main",
            "--output",
            &sample_path.display().to_string(),
        ]))?;
        let report: OperatorStintSampleReport =
            serde_json::from_str(&report_output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.sample_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(report.command, "operator-stint sample");
        assert_eq!(report.mode, "write");
        assert!(sample_path.is_file());
        assert_eq!(report.sample.repository.repository.owner, "brittonr");
        assert_eq!(report.sample.repository.head_ref.as_deref(), Some("abc123"));
        report
            .sample
            .validate(OperatorBounds::conservative_default())?;

        let stint_output = run_cli(&string_args(&[
            "operator-stint",
            "--input",
            &sample_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--dry-run",
        ]))?;
        let stint_report: OperatorStintArtifactsReport = serde_json::from_str(&stint_output)
            .map_err(|error| remora_core::Error::InvalidPolicy {
                field: "test.stint_report",
                reason: error.to_string(),
            })?;
        assert_eq!(stint_report.receipt_count, 1);
        assert!(state_dir.join(OPERATOR_STINT_FILE).is_file());
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&sample_path);
        Ok(())
    }

    #[test]
    fn operator_stint_sample_stdout_is_valid_stint_json() -> Result<()> {
        let output = run_cli(&string_args(&[
            "operator-stint",
            "sample",
            "--id",
            "stdout-sample",
            "--forge",
            "plain-git",
        ]))?;
        let stint: OperatorStint = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.sample_stdout",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(stint.id, "stdout-sample");
        assert_eq!(stint.repository.repository.forge, ForgeKind::PlainGit);
        stint.validate(OperatorBounds::conservative_default())
    }

    #[test]
    fn review_schedule_status_reports_operator_summary_and_fail_on_selectors() -> Result<()> {
        let schedule_state_dir = test_temp_path("remora-cli-review-schedule-operator-status");
        let operator_state_dir = test_temp_path("remora-cli-operator-status-source");
        let input_path = test_temp_path("remora-cli-operator-status-input.json");
        let _ = fs::remove_dir_all(&schedule_state_dir);
        let _ = fs::remove_dir_all(&operator_state_dir);
        let _ = fs::remove_file(&input_path);
        let config_path = write_temp_json(
            "remora-cli-review-schedule-operator-status-config.json",
            &sample_schedule_config(),
        )?;
        let dirty_stint = sample_operator_stint(DirtyState::Dirty, BudgetDecision::Continue);
        fs::write(&input_path, to_json(&dirty_stint)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.operator_status_input",
                reason: error.to_string(),
            }
        })?;
        let _ = run_cli(&string_args(&[
            "operator-stint",
            "--input",
            &input_path.display().to_string(),
            "--state-dir",
            &operator_state_dir.display().to_string(),
            "--dry-run",
        ]))?;
        let _ = run_cli(&string_args(&[
            "review-schedule",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &schedule_state_dir.display().to_string(),
            "--dry-run",
            "--observed-at-unix-ms",
            "1",
        ]))?;
        let output = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &schedule_state_dir.display().to_string(),
            "--operator-state-dir",
            &operator_state_dir.display().to_string(),
        ]))?;
        let status: ReviewScheduleStatusReport =
            serde_json::from_str(&output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.status_output",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(status.operator_status.dirty_state, "dirty");
        assert_eq!(status.operator_status.commit_status, "success");
        assert!(status.operator_status.dirty_after_mutation);
        assert_eq!(status.operator_status.active_openspec_queue.len(), 1);
        let fail_on = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &schedule_state_dir.display().to_string(),
            "--operator-state-dir",
            &operator_state_dir.display().to_string(),
            "--fail-on",
            "dirty_after_mutation",
        ]));
        assert!(matches!(
            fail_on,
            Err(remora_core::Error::InvalidPolicy {
                field: "review_schedule.status.fail_on",
                ..
            })
        ));
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_dir_all(&schedule_state_dir);
        let _ = fs::remove_dir_all(&operator_state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_status_reports_operator_only_without_schedule_state() -> Result<()> {
        let schedule_state_dir =
            test_temp_path("remora-cli-review-schedule-operator-only-status");
        let operator_state_dir = test_temp_path("remora-cli-operator-only-source");
        let input_path = test_temp_path("remora-cli-operator-only-input.json");
        let _ = fs::remove_dir_all(&schedule_state_dir);
        let _ = fs::remove_dir_all(&operator_state_dir);
        let _ = fs::remove_file(&input_path);
        let mut stint = sample_operator_stint(DirtyState::Clean, BudgetDecision::Continue);
        stint.repository.active_openspec_changes.clear();
        fs::write(&input_path, to_json(&stint)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.operator_only_input",
                reason: error.to_string(),
            }
        })?;
        let _ = run_cli(&string_args(&[
            "operator-stint",
            "--input",
            &input_path.display().to_string(),
            "--state-dir",
            &operator_state_dir.display().to_string(),
            "--dry-run",
        ]))?;
        let output = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &schedule_state_dir.display().to_string(),
            "--operator-state-dir",
            &operator_state_dir.display().to_string(),
        ]))?;
        let status: ReviewScheduleStatusReport =
            serde_json::from_str(&output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.operator_only_status_output",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(status.mode, "operator-only");
        assert_eq!(status.health, "ok");
        assert_eq!(status.run_count, 0);
        assert_eq!(status.operator_status.active_openspec_queue.len(), 0);
        assert!(
            status
                .operator_status
                .next_step
                .contains("no active queue exists")
        );
        assert!(
            schedule_state_dir
                .join(REVIEW_SCHEDULE_LAST_STATUS_FILE)
                .is_file()
        );
        let fail_on = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &schedule_state_dir.display().to_string(),
            "--operator-state-dir",
            &operator_state_dir.display().to_string(),
            "--fail-on",
            "missing_receipts",
        ]))?;
        let fail_on_status: ReviewScheduleStatusReport =
            serde_json::from_str(&fail_on).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.operator_only_fail_on_output",
                    reason: error.to_string(),
                }
            })?;
        assert!(!fail_on_status.alerting);
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_dir_all(&schedule_state_dir);
        let _ = fs::remove_dir_all(&operator_state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_status_operator_only_fail_on_missing_receipts() -> Result<()> {
        let schedule_state_dir =
            test_temp_path("remora-cli-review-schedule-operator-only-fail-on");
        let operator_state_dir = test_temp_path("remora-cli-operator-only-fail-on-source");
        let input_path = test_temp_path("remora-cli-operator-only-fail-on-input.json");
        let _ = fs::remove_dir_all(&schedule_state_dir);
        let _ = fs::remove_dir_all(&operator_state_dir);
        let _ = fs::remove_file(&input_path);
        let mut stint = sample_operator_stint(DirtyState::Clean, BudgetDecision::Continue);
        stint.receipts.clear();
        stint.verified_commit = None;
        fs::write(&input_path, to_json(&stint)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.operator_only_missing_receipts_input",
                reason: error.to_string(),
            }
        })?;
        let _ = run_cli(&string_args(&[
            "operator-stint",
            "--input",
            &input_path.display().to_string(),
            "--state-dir",
            &operator_state_dir.display().to_string(),
            "--dry-run",
        ]))?;
        let fail_on = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &schedule_state_dir.display().to_string(),
            "--operator-state-dir",
            &operator_state_dir.display().to_string(),
            "--fail-on",
            "missing_receipts",
        ]));
        assert!(matches!(
            fail_on,
            Err(remora_core::Error::InvalidPolicy {
                field: "review_schedule.status.fail_on",
                ..
            })
        ));
        assert!(
            schedule_state_dir
                .join(REVIEW_SCHEDULE_LAST_STATUS_FILE)
                .is_file()
        );
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_dir_all(&schedule_state_dir);
        let _ = fs::remove_dir_all(&operator_state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_dry_run_writes_planned_items_and_retains_runs() -> Result<()> {
        let state_dir = test_temp_path("remora-cli-review-schedule-state");
        let _ = fs::remove_dir_all(&state_dir);
        let config_path = write_temp_json(
            "remora-cli-review-schedule-config.json",
            &sample_schedule_config(),
        )?;
        let old_a = state_dir.join("runs/0000-aaa-old");
        let old_b = state_dir.join("runs/9999-old-b");
        fs::create_dir_all(&old_a).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        fs::create_dir_all(&old_b).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;

        let output = run_cli(&string_args(&[
            "review-schedule",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--dry-run",
            "--observed-at-unix-ms",
            "1",
        ]))?;
        let _ = fs::remove_file(&config_path);

        assert!(output.contains("\"command\": \"review-schedule\""));
        assert!(output.contains("\"mode\": \"dry-run\""));
        assert!(output.contains("\"run_count\": 1"));
        assert!(output.contains("\"planned_count\": 1"));
        assert!(output.contains("\"skipped_count\": 1"));
        assert!(state_dir.join("review-schedule-report.json").exists());
        assert!(state_dir.join("review-schedule-rollup.json").exists());
        assert!(state_dir.join("review-schedule-index.json").exists());
        assert!(output.contains("\"rollup_report_path\""));
        assert!(output.contains("\"index_report_path\""));
        let rollup: ReviewScheduleRollupReport =
            read_json_file(&state_dir.join("review-schedule-rollup.json"))?;
        assert_eq!(rollup.command, "review-schedule-rollup");
        assert_eq!(rollup.run_count, 1);
        assert_eq!(rollup.planned_count, 1);
        assert_eq!(rollup.skipped_count, 1);
        assert_eq!(rollup.dashboard_count, 0);
        let index: ReviewScheduleIndexReport =
            read_json_file(&state_dir.join("review-schedule-index.json"))?;
        assert_eq!(index.command, "review-schedule-index");
        assert_eq!(
            index.latest_schedule_report_path,
            state_dir
                .join("review-schedule-report.json")
                .display()
                .to_string()
        );
        assert_eq!(
            index.latest_rollup_report_path,
            state_dir
                .join("review-schedule-rollup.json")
                .display()
                .to_string()
        );
        assert_eq!(index.retained_rollups.len(), 1);
        assert!(
            state_dir
                .join("runs/0000-acme-project-7/review-schedule-item.json")
                .exists()
        );
        assert!(!old_a.exists());
        assert!(old_b.exists());
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_dry_run_validates_discovery_without_token() -> Result<()> {
        let state_dir = test_temp_path("remora-cli-review-schedule-discovery-dry-run");
        let _ = fs::remove_dir_all(&state_dir);
        let mut config = sample_schedule_config();
        let repository = config.schedule.repositories.first_mut().ok_or(
            remora_core::Error::InvalidPolicy {
                field: "test_schedule",
                reason: "missing schedule repository".to_owned(),
            },
        )?;
        repository.discover_open_change_requests = true;
        repository.discovery_base_branch = Some("main".to_owned());
        repository.discovery_limit = 2;

        let config_path = write_temp_json(
            "remora-cli-review-schedule-discovery-config.json",
            &config,
        )?;
        let output = run_cli(&string_args(&[
            "review-schedule",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--dry-run",
        ]))?;
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);

        assert!(output.contains("\"mode\": \"dry-run\""));
        assert!(output.contains("\"planned_count\": 1"));
        Ok(())
    }

    #[test]
    fn review_schedule_repository_reasoning_override_is_reported_in_dry_run() -> Result<()> {
        let state_dir = test_temp_path("remora-cli-review-schedule-reasoning-override");
        let _ = fs::remove_dir_all(&state_dir);
        let mut config = sample_schedule_config();
        let repository = config.schedule.repositories.first_mut().ok_or(
            remora_core::Error::InvalidPolicy {
                field: "test_schedule",
                reason: "missing schedule repository".to_owned(),
            },
        )?;
        let mut qwen_profile = default_reasoning_policy();
        qwen_profile.cli = "clankers".to_owned();
        qwen_profile.binary = "./clankers".to_owned();
        qwen_profile.toolsets = Some("none".to_owned());
        qwen_profile.model = Some("user.Qwen3.6-35B-A3B".to_owned());
        qwen_profile.provider = None;
        config
            .reasoning_profiles
            .insert("qwen36_local".to_owned(), qwen_profile);
        let mut override_policy = default_reasoning_policy();
        override_policy.cli = "clankers".to_owned();
        override_policy.binary = "./clankers".to_owned();
        override_policy.profile = Some("openai_codex".to_owned());
        override_policy.toolsets = Some("none".to_owned());
        override_policy.model = Some("openai-codex/gpt-5.3-codex".to_owned());
        override_policy.provider = Some("openai-codex".to_owned());
        override_policy.fallbacks = vec!["qwen36_local".to_owned()];
        repository.reasoning = Some(override_policy);

        let config_path = write_temp_json(
            "remora-cli-review-schedule-reasoning-override-config.json",
            &config,
        )?;
        let output = run_cli(&string_args(&[
            "review-schedule",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--dry-run",
        ]))?;

        assert!(output.contains("\"reasoning_cli\": \"clankers\""));
        assert!(output.contains("\"reasoning_primary_profile\": \"openai_codex\""));
        assert!(output.contains("\"reasoning_model\": \"openai-codex/gpt-5.3-codex\""));
        assert!(output.contains("\"reasoning_provider\": \"openai-codex\""));
        assert!(output.contains("\"reasoning_fallbacks\": ["));
        assert!(output.contains("\"qwen36_local\""));
        assert!(output.contains("\"planned_count\": 1"));

        let schedule: ReviewScheduleReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.schedule_json",
                reason: error.to_string(),
            }
        })?;
        let rollup: ReviewScheduleRollupReport =
            read_json_file(Path::new(&schedule.rollup_report_path))?;
        assert!(rollup
            .reasoning_primary_profile_counts
            .iter()
            .any(|count| count.profile == "openai_codex" && count.count == 1));
        assert!(rollup
            .reasoning_fallback_profile_counts
            .iter()
            .any(|count| count.profile == "qwen36_local" && count.count == 1));

        let summary_output = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        assert!(summary_output.contains("\"profile\": \"openai_codex\""));
        assert!(summary_output.contains("\"profile\": \"qwen36_local\""));
        let status_output = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        assert!(status_output.contains("\"profile\": \"openai_codex\""));
        assert!(status_output.contains("\"profile\": \"qwen36_local\""));
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn config_rejects_invalid_scheduled_repository_reasoning_override() -> Result<()> {
        let mut config = sample_schedule_config();
        let repository = config.schedule.repositories.first_mut().ok_or(
            remora_core::Error::InvalidPolicy {
                field: "test_schedule",
                reason: "missing schedule repository".to_owned(),
            },
        )?;
        let mut override_policy = default_reasoning_policy();
        override_policy.cli = "ambient-shell".to_owned();
        repository.reasoning = Some(override_policy);

        let result = validate_operator_config(&config);
        assert!(matches!(
            result,
            Err(remora_core::Error::InvalidPolicy {
                field: "schedule.repositories.reasoning",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_schedule_lock_rejects_overlap() -> Result<()> {
        let state_dir = test_temp_path("remora-cli-review-schedule-lock");
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        fs::write(state_dir.join("review-schedule.lock"), "existing\n").map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_lock",
                reason: error.to_string(),
            }
        })?;
        let config_path = write_temp_json(
            "remora-cli-review-schedule-lock-config.json",
            &sample_schedule_config(),
        )?;

        let result = run_cli(&string_args(&[
            "review-schedule",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--dry-run",
        ]));
        assert!(matches!(
            result,
            Err(remora_core::Error::InvalidPolicy {
                field: "review_schedule.lock",
                ..
            })
        ));
        let pre_run_failure_path = state_dir.join(REVIEW_SCHEDULE_PRE_RUN_FAILURE_FILE);
        let pre_run_failure: ReviewSchedulePreRunFailureReport =
            read_json_file(&pre_run_failure_path)?;
        assert_eq!(pre_run_failure.status, "failed");
        assert_eq!(pre_run_failure.health, "alert");
        assert_eq!(
            pre_run_failure.failure_code,
            ReviewScheduleFailureCode::LockContention
        );
        let status_output = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &state_dir.display().to_string(),
            "--format",
            "json",
        ]))?;
        let status: ReviewScheduleStatusReport =
            serde_json::from_str(&status_output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test_status_json",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(status.health, "alert");
        assert!(status.alerting);
        assert_eq!(status.mode, "pre-run-failure");
        assert_eq!(status.failed_count, 1);
        assert_eq!(status.pre_run_failure_count, 1);
        assert_eq!(status.failure_code_counts.len(), 1);
        let pre_run_status_result = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &state_dir.display().to_string(),
            "--format",
            "text",
            "--fail-on",
            "pre_run_failure",
        ]));
        assert!(matches!(
            pre_run_status_result,
            Err(remora_core::Error::InvalidPolicy {
                field: "review_schedule.status.fail_on",
                ..
            })
        ));
        let last_status_path = state_dir.join(REVIEW_SCHEDULE_LAST_STATUS_FILE);
        let last_status: ReviewScheduleLastStatusReport = read_json_file(&last_status_path)?;
        assert_eq!(last_status.health, "alert");
        assert_eq!(last_status.mode, "pre-run-failure");
        assert_eq!(last_status.pre_run_failure_count, 1);
        assert_eq!(last_status.fail_on_selector_count, 1);
        assert_eq!(last_status.matched_selector_count, 1);
        assert!(
            last_status
                .matched_selectors
                .iter()
                .any(|selector| selector == "pre_run_failure")
        );
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn review_dry_run_plans_reasoning_and_review_effects() -> Result<()> {
        let path = write_temp_json("remora-cli-review-input.json", &sample_review_input())?;
        let args = string_args(&[
            "review",
            "--input",
            &path.display().to_string(),
            "--dry-run",
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&path);

        assert!(output.contains("\"command\": \"review\""));
        assert!(output.contains("\"mode\": \"dry-run\""));
        assert!(output.contains("\"command\": \"review\""));
        assert!(output.contains("ReviewDiff"));
        assert!(output.contains("PostReviewComment"));
        assert!(output.contains("SubmitReview"));
        assert!(output.contains("\"publication_report\": null"));
        Ok(())
    }

    #[test]
    fn review_report_exposes_escalation_notes() -> Result<()> {
        let mut input = sample_review_input();
        let file =
            input
                .diff
                .files
                .first_mut()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.diff.files",
                    reason: "missing sample file".to_owned(),
                })?;
        file.inline_anchors.clear();
        let path = write_temp_json("remora-cli-review-escalations-input.json", &input)?;
        let args = string_args(&[
            "review",
            "--input",
            &path.display().to_string(),
            "--dry-run",
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&path);

        assert!(output.contains("\"escalation_note_count\": 1"));
        assert!(output.contains("\"escalation_reason_code_counts\""));
        assert!(output.contains("\"count\": 1"));
        assert!(output.contains("\"escalation_notes\""));
        assert!(output.contains("requested inline review comment could not be anchored"));
        assert!(output.contains("\"reason_code\": \"unanchored_inline_comment\""));
        assert!(output.contains("\"finding_count\": 1"));
        assert!(output.contains("\"file_path\": \"src/lib.rs\""));
        Ok(())
    }

    #[test]
    fn review_publish_dry_run_validates_neutral_review_effects_without_provider() -> Result<()> {
        let path = write_temp_json(
            "remora-cli-review-publish-input.json",
            &sample_review_input(),
        )?;
        let args = string_args(&[
            "review",
            "--input",
            &path.display().to_string(),
            "--publish-dry-run",
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&path);

        assert!(output.contains("\"mode\": \"publish-dry-run\""));
        assert!(output.contains("\"posted_comment_count\": 1"));
        assert!(output.contains("\"submitted_review_count\": 1"));
        assert!(output.contains("review-comment-1"));
        assert!(output.contains("\"routing_reason_code_counts\""));
        assert!(output.contains("\"routing_reason_code\": \"inline_posted\""));
        assert!(output.contains("\"count\": 1"));
        assert!(output.contains("\"comment_details\""));
        assert!(output.contains("\"channel\": \"inline\""));
        assert!(output.contains("\"routing_reason_code\": \"inline_posted\""));
        Ok(())
    }

    #[test]
    fn review_publication_report_records_issue_thread_fallback_channel() -> Result<()> {
        let repository = default_repository();
        let comment = ReviewCommentDraft {
            change_request_id: "cr-7".to_owned(),
            file_path: "src/lib.rs".to_owned(),
            line_range: Some(LineRange { start: 3, end: 3 }),
            body: "Fallback comment.".to_owned(),
            severity: ReviewSeverity::Warning,
            inline_anchor: None,
        };
        let effects = vec![Effect::PostReviewComment { comment }];
        let report = publish_review_effects_dry_run(
            &repository,
            ForgeCapabilities::full_review_forge(),
            &effects,
        )?;

        assert_eq!(report.posted_comment_count, 1);
        assert_eq!(report.comment_details.len(), 1);
        let detail =
            report
                .comment_details
                .first()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.comment_details",
                    reason: "expected one comment detail".to_owned(),
                })?;
        assert_eq!(detail.channel, ReviewCommentPublicationChannel::IssueThread);
        let count = report.routing_reason_code_counts.first().ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "test.routing_reason_code_counts",
                reason: "expected one routing reason code count".to_owned(),
            }
        })?;
        assert_eq!(
            count.routing_reason_code,
            ReviewCommentRoutingReasonCode::MissingInlineAnchor
        );
        assert_eq!(count.count, 1);
        assert_eq!(
            detail.routing_reason_code,
            ReviewCommentRoutingReasonCode::MissingInlineAnchor
        );
        let ranged_comment = ReviewCommentDraft {
            change_request_id: "cr-7".to_owned(),
            file_path: "src/lib.rs".to_owned(),
            line_range: Some(LineRange { start: 3, end: 5 }),
            body: "Ranged fallback comment.".to_owned(),
            severity: ReviewSeverity::Warning,
            inline_anchor: Some(ReviewInlineAnchor {
                commit_id: "abc123".to_owned(),
                file_path: "src/lib.rs".to_owned(),
                line: 5,
                side: ReviewInlineSide::Right,
                start_line: Some(3),
                start_side: Some(ReviewInlineSide::Right),
            }),
        };
        assert_eq!(
            review_comment_routing_reason_code(
                &ranged_comment,
                ReviewCommentPublicationChannel::IssueThread,
            ),
            ReviewCommentRoutingReasonCode::RangeUnsupported
        );
        Ok(())
    }

    #[test]
    fn review_publish_execute_requires_config_before_provider() -> Result<()> {
        let path = write_temp_json(
            "remora-cli-review-publish-execute-no-config-input.json",
            &sample_forgejo_review_input(),
        )?;
        let result = run_cli(&string_args(&[
            "review",
            "--input",
            &path.display().to_string(),
            "--publish-execute",
        ]));
        let _ = fs::remove_file(&path);

        assert!(matches!(
            result,
            Err(remora_core::Error::InvalidPolicy {
                field: "review.config",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_publish_execute_rejects_repository_mismatch_before_token() -> Result<()> {
        let input_path = write_temp_json(
            "remora-cli-review-publish-execute-mismatch-input.json",
            &sample_review_input(),
        )?;
        let config_path = write_temp_json(
            "remora-cli-review-publish-execute-mismatch-config.json",
            &sample_enabled_publication_config(),
        )?;
        let result = run_cli(&string_args(&[
            "review",
            "--input",
            &input_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--publish-execute",
        ]));
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_file(&config_path);

        assert!(matches!(
            result,
            Err(remora_core::Error::InvalidPolicy {
                field: "review.repository",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_publish_execute_resolves_token_only_after_readiness() -> Result<()> {
        let input_path = write_temp_json(
            "remora-cli-review-publish-execute-token-input.json",
            &sample_forgejo_review_input(),
        )?;
        let config_path = write_temp_json(
            "remora-cli-review-publish-execute-token-config.json",
            &sample_enabled_publication_config(),
        )?;
        let result = run_cli(&string_args(&[
            "review",
            "--input",
            &input_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--publish-execute",
        ]));
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_file(&config_path);

        assert!(matches!(
            result,
            Err(remora_core::Error::InvalidPolicy {
                field: "forgejo.token.env",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_orchestrate_from_input_writes_fixed_artifacts() -> Result<()> {
        let state_dir = test_temp_path("remora-review-orchestrate-artifacts");
        let _ = fs::remove_dir_all(&state_dir);
        let input_path = write_temp_json(
            "remora-cli-review-orchestrate-input.json",
            &sample_review_input(),
        )?;
        let config_path = write_temp_json(
            "remora-cli-review-orchestrate-config.json",
            &sample_operator_config(),
        )?;
        let output = run_cli(&string_args(&[
            "review-orchestrate",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--input",
            &input_path.display().to_string(),
            "--publish-dry-run",
        ]))?;
        let report: ReviewOrchestrationReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_json",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.command, "review-orchestrate");
        assert_eq!(report.input_source, "input-file");
        assert_eq!(report.stage_count, 7);
        assert!(state_dir.join("review-input.json").exists());
        assert!(state_dir.join("inline-anchor-coverage.json").exists());
        assert!(state_dir.join("review-report.json").exists());
        assert_eq!(
            report.inline_anchor_coverage_path,
            state_dir
                .join("inline-anchor-coverage.json")
                .display()
                .to_string()
        );
        let coverage: InlineAnchorCoverageReport =
            read_json_file(&state_dir.join("inline-anchor-coverage.json"))?;
        assert_eq!(coverage.command, "review-orchestrate");
        assert_eq!(coverage.total_anchor_count, 1);
        assert_eq!(coverage.right_anchor_count, 1);
        assert_eq!(coverage.left_anchor_count, 0);
        assert!(state_dir.join("review-report.json").exists());
        assert!(state_dir.join("review-hermes-requests.json").exists());
        assert!(state_dir.join("review-publish-report.json").exists());
        assert!(state_dir.join("review-dashboard.json").exists());
        assert!(state_dir.join("review-product-report.json").exists());
        assert_eq!(
            report.review_product_report_path,
            state_dir
                .join("review-product-report.json")
                .display()
                .to_string()
        );
        assert_eq!(
            report.review_product_template_path.as_deref(),
            Some("config/remora/review-product-template.ncl")
        );
        assert!(state_dir.join("knowledge-base.json").exists());
        assert!(state_dir.join("walkthrough.json").exists());
        assert!(state_dir.join("reviewer-lifecycle.json").exists());
        assert!(state_dir.join("finishing-touches.json").exists());
        assert!(state_dir.join("analyzer-catalog.json").exists());
        assert!(state_dir.join("issue-workflow.json").exists());
        assert!(state_dir.join("review-orchestration-report.json").exists());
        let review_report: ReviewRunReport = read_json_file(&state_dir.join("review-report.json"))?;
        assert_eq!(review_report.mode, "orchestrate");
        assert!(review_report.publication_report.is_some());
        let dashboard: ReviewDashboardReport =
            read_json_file(&state_dir.join("review-dashboard.json"))?;
        assert_eq!(dashboard.command, "review-dashboard");
        assert_eq!(dashboard.finding_count, review_report.finding_count);
        assert_eq!(dashboard.total_anchor_count, coverage.total_anchor_count);
        assert_eq!(dashboard.posted_comment_count, 1);
        assert!(dashboard.publish_report_path.is_some());
        assert!(!dashboard.routing_reason_code_counts.is_empty());
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_rollup_aggregates_child_dashboard_counts() -> Result<()> {
        let state_dir = test_temp_path("remora-review-schedule-rollup");
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test.state_dir",
            reason: error.to_string(),
        })?;
        let repository = sample_review_input().repository;
        let dashboard_path = state_dir.join("review-dashboard.json");
        let dashboard = ReviewDashboardReport {
            command: "review-dashboard".to_owned(),
            repository: repository.clone(),
            change_request_id: "7".to_owned(),
            review_report_path: state_dir.join("review-report.json").display().to_string(),
            inline_anchor_coverage_path: state_dir
                .join("inline-anchor-coverage.json")
                .display()
                .to_string(),
            publish_report_path: Some(
                state_dir
                    .join("review-publish-report.json")
                    .display()
                    .to_string(),
            ),
            finding_count: 2,
            effect_count: 3,
            escalation_note_count: 1,
            escalation_reason_code_counts: vec![ReviewEscalationReasonCodeCount {
                reason_code: ReviewEscalationReasonCode::UnanchoredInlineComment,
                count: 1,
            }],
            total_anchor_count: 4,
            left_anchor_count: 1,
            right_anchor_count: 3,
            files_with_anchors: 2,
            posted_comment_count: 1,
            routing_reason_code_counts: vec![ReviewCommentRoutingReasonCodeCount {
                routing_reason_code: ReviewCommentRoutingReasonCode::MissingInlineAnchor,
                count: 1,
            }],
            reasoning_attempt_count: 0,
            reasoning_fallback_attempt_count: 0,
            reasoning_accepted_attempt_index: None,
            reasoning_accepted_fallback: false,
            reasoning_attempts: Vec::new(),
        };
        write_json_file(&dashboard_path, &dashboard)?;
        let runs = vec![ReviewScheduleRunReport {
            provider: ProviderKind::Forgejo,
            repository,
            change_request_id: "7".to_owned(),
            reasoning_cli: "hermes".to_owned(),
            reasoning_primary_profile: None,
            reasoning_model: None,
            reasoning_provider: None,
            reasoning_fallbacks: Vec::new(),
            reasoning_report_path: None,
            reasoning_attempts: Vec::new(),
            reasoning_attempt_count: 0,
            reasoning_primary_attempt_count: 0,
            reasoning_fallback_attempt_count: 0,
            reasoning_accepted_attempt_index: None,
            reasoning_accepted_primary: false,
            reasoning_accepted_fallback: false,
            state_dir: state_dir.display().to_string(),
            status: "ok".to_owned(),
            failure_code: None,
            review_report_path: Some(state_dir.join("review-report.json").display().to_string()),
            review_dashboard_path: Some(dashboard_path.display().to_string()),
            error: None,
        }];
        let rollup = review_schedule_rollup_report(
            "execute",
            &state_dir,
            &state_dir.join("review-schedule-report.json"),
            0,
            &runs,
        )?;
        assert_eq!(rollup.dashboard_count, 1);
        assert_eq!(rollup.ok_count, 1);
        assert_eq!(rollup.finding_count, 2);
        assert_eq!(rollup.total_anchor_count, 4);
        assert_eq!(rollup.posted_comment_count, 1);
        let escalation_count = rollup
            .escalation_reason_code_counts
            .first()
            .ok_or_else(|| remora_core::Error::InvalidPolicy {
                field: "test.escalation_reason_code_counts",
                reason: "expected escalation reason-code count".to_owned(),
            })?;
        let routing_count = rollup.routing_reason_code_counts.first().ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "test.routing_reason_code_counts",
                reason: "expected routing reason-code count".to_owned(),
            }
        })?;
        assert_eq!(escalation_count.count, 1);
        assert_eq!(routing_count.count, 1);
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_index_retains_bounded_latest_rollups() -> Result<()> {
        let state_dir = test_temp_path("remora-review-schedule-index");
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test.state_dir",
            reason: error.to_string(),
        })?;
        let index_path = state_dir.join("review-schedule-index.json");
        let existing = ReviewScheduleIndexReport {
            command: "review-schedule-index".to_owned(),
            state_dir: state_dir.display().to_string(),
            latest_schedule_report_path: "previous-schedule-b.json".to_owned(),
            latest_rollup_report_path: "previous-rollup-b.json".to_owned(),
            retained_rollups: vec![
                ReviewScheduleIndexEntry {
                    schedule_report_path: "previous-schedule-a.json".to_owned(),
                    rollup_report_path: "previous-rollup-a.json".to_owned(),
                },
                ReviewScheduleIndexEntry {
                    schedule_report_path: "previous-schedule-b.json".to_owned(),
                    rollup_report_path: "previous-rollup-b.json".to_owned(),
                },
            ],
        };
        write_json_file(&index_path, &existing)?;
        let latest_schedule_path = state_dir.join("review-schedule-report.json");
        let latest_rollup_path = state_dir.join("review-schedule-rollup.json");
        let index = review_schedule_index_report(
            &state_dir,
            &index_path,
            &latest_schedule_path,
            &latest_rollup_path,
            2,
        )?;
        assert_eq!(index.command, "review-schedule-index");
        assert_eq!(
            index.latest_schedule_report_path,
            latest_schedule_path.display().to_string()
        );
        assert_eq!(
            index.latest_rollup_report_path,
            latest_rollup_path.display().to_string()
        );
        assert_eq!(index.retained_rollups.len(), 2);
        let first =
            index
                .retained_rollups
                .first()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.retained_rollups",
                    reason: "expected first retained rollup".to_owned(),
                })?;
        let latest =
            index
                .retained_rollups
                .last()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.retained_rollups",
                    reason: "expected latest retained rollup".to_owned(),
                })?;
        assert_eq!(first.rollup_report_path, "previous-rollup-b.json");
        assert_eq!(
            latest.rollup_report_path,
            latest_rollup_path.display().to_string()
        );
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn review_schedule_failure_codes_classify_known_families() -> Result<()> {
        let mut runs = Vec::new();
        for error in [
            "invalid policy `review_schedule.lock`: another scheduled review run is already active",
            "invalid policy `operator_config`: config field rejected",
            "invalid policy `github.review_fetch`: HTTP provider status failed",
            "unexpected child failure",
        ] {
            runs.push(ReviewScheduleRunReport {
                provider: ProviderKind::Forgejo,
                repository: sample_review_input().repository,
                change_request_id: "7".to_owned(),
                reasoning_cli: "hermes".to_owned(),
                reasoning_primary_profile: None,
                reasoning_model: None,
                reasoning_provider: None,
                reasoning_fallbacks: Vec::new(),
                reasoning_report_path: None,
                reasoning_attempts: Vec::new(),
                reasoning_attempt_count: 0,
                reasoning_primary_attempt_count: 0,
                reasoning_fallback_attempt_count: 0,
                reasoning_accepted_attempt_index: None,
                reasoning_accepted_primary: false,
                reasoning_accepted_fallback: false,
                state_dir: "state".to_owned(),
                status: "failed".to_owned(),
                failure_code: None,
                review_report_path: None,
                review_dashboard_path: None,
                error: Some(error.to_owned()),
            });
        }
        let counts = review_schedule_failure_code_counts(&runs)?;
        for expected in [
            ReviewScheduleFailureCode::LockContention,
            ReviewScheduleFailureCode::ConfigError,
            ReviewScheduleFailureCode::ProviderFailure,
            ReviewScheduleFailureCode::Other,
        ] {
            let count = counts
                .iter()
                .find(|count| count.failure_code == expected)
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.failure_code_counts",
                    reason: "expected failure-code count".to_owned(),
                })?;
            assert_eq!(count.count, 1);
        }
        assert_eq!(
            review_schedule_child_failure_code(&remora_core::Error::InvalidPolicy {
                field: "review_orchestrate.input",
                reason: "missing input".to_owned(),
            }),
            ReviewScheduleFailureCode::ChildReviewFailure
        );
        assert_eq!(
            review_schedule_failure_code_from_text(
                "invalid policy `review_schedule.lock`: another scheduled review run is already active",
            ),
            ReviewScheduleFailureCode::LockContention
        );
        Ok(())
    }
    #[test]
    fn review_schedule_projects_reasoning_attempts_into_rollup() -> Result<()> {
        let attempts = vec![
            ReasoningAttemptEvidence {
                role: "primary".to_owned(),
                profile: None,
                attempt_index: 0,
                cli: "clankers".to_owned(),
                provider: Some("openai-codex".to_owned()),
                model: Some("openai-codex/gpt-5.3-codex".to_owned()),
                status: "failed".to_owned(),
                failure_code: Some("invalid_json".to_owned()),
            },
            ReasoningAttemptEvidence {
                role: "fallback".to_owned(),
                profile: Some("qwen36-local".to_owned()),
                attempt_index: 1,
                cli: "clankers".to_owned(),
                provider: Some("qwen".to_owned()),
                model: Some("qwen3".to_owned()),
                status: "accepted".to_owned(),
                failure_code: None,
            },
        ];
        let stage = ReasoningStageReport {
            command: "hermes".to_owned(),
            mode: "execute".to_owned(),
            request_count: 1,
            reports: vec![ReasoningAskReport {
                command: "hermes ask".to_owned(),
                mode: "execute".to_owned(),
                purpose: remora_core::HermesPurpose::AssessUpdateRisk,
                status: "ok".to_owned(),
                raw_response: None,
                validated_summary: Some("accepted fallback".to_owned()),
                typed_response: None,
                attempts: attempts.clone(),
                accepted_attempt_index: Some(1),
            }],
        };
        let (projected_attempts, accepted_attempt_index) =
            reasoning_attempt_projection_from_stage_report(&stage);
        assert_eq!(projected_attempts, attempts);
        assert_eq!(accepted_attempt_index, Some(1));

        let run = ReviewScheduleRunReport {
            provider: ProviderKind::GitHub,
            repository: sample_review_input().repository,
            change_request_id: "7".to_owned(),
            reasoning_cli: "clankers".to_owned(),
            reasoning_primary_profile: Some("openai_codex".to_owned()),
            reasoning_model: Some("openai-codex/gpt-5.3-codex".to_owned()),
            reasoning_provider: Some("openai-codex".to_owned()),
            reasoning_fallbacks: vec!["qwen36-local".to_owned()],
            reasoning_report_path: Some("review-hermes-report.json".to_owned()),
            reasoning_attempts: projected_attempts,
            reasoning_attempt_count: 2,
            reasoning_primary_attempt_count: 1,
            reasoning_fallback_attempt_count: 1,
            reasoning_accepted_attempt_index: accepted_attempt_index,
            reasoning_accepted_primary: false,
            reasoning_accepted_fallback: true,
            state_dir: "state".to_owned(),
            status: "ok".to_owned(),
            failure_code: None,
            review_report_path: None,
            review_dashboard_path: None,
            error: None,
        };
        let state_dir = test_temp_path("remora-review-schedule-reasoning-rollup");
        let rollup = review_schedule_rollup_report(
            "execute",
            &state_dir,
            &state_dir.join("review-schedule-report.json"),
            0,
            &[run],
        )?;
        assert_eq!(rollup.reasoning_attempt_count, 2);
        assert_eq!(rollup.reasoning_primary_attempt_count, 1);
        assert_eq!(rollup.reasoning_fallback_attempt_count, 1);
        assert_eq!(rollup.reasoning_accepted_primary_count, 0);
        assert_eq!(rollup.reasoning_accepted_fallback_count, 1);
        assert!(rollup
            .reasoning_primary_profile_counts
            .iter()
            .any(|count| count.profile == "openai_codex" && count.count == 1));
        assert!(rollup
            .reasoning_fallback_profile_counts
            .iter()
            .any(|count| count.profile == "qwen36-local" && count.count == 1));
        assert!(rollup
            .reasoning_accepted_profile_counts
            .iter()
            .any(|count| count.profile == "qwen36-local" && count.count == 1));
        assert!(rollup
            .reasoning_failed_attempt_profile_counts
            .iter()
            .any(|count| count.profile == "inline" && count.count == 1));
        Ok(())
    }

    #[test]
    fn failed_review_reasoning_report_path_preserves_failed_attempt_projection() -> Result<()> {
        let state_dir = test_temp_path("remora-review-schedule-failed-reasoning-projection");
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test.state_dir",
            reason: error.to_string(),
        })?;
        let attempts = vec![
            ReasoningAttemptEvidence {
                role: "primary".to_owned(),
                profile: None,
                attempt_index: 0,
                cli: "clankers".to_owned(),
                provider: Some("openai-codex".to_owned()),
                model: Some("openai-codex/gpt-5.3-codex".to_owned()),
                status: "failed".to_owned(),
                failure_code: Some("timeout".to_owned()),
            },
            ReasoningAttemptEvidence {
                role: "fallback".to_owned(),
                profile: Some("fallback-0".to_owned()),
                attempt_index: 1,
                cli: "clankers".to_owned(),
                provider: Some("qwen".to_owned()),
                model: Some("user.Qwen3.6-35B-A3B".to_owned()),
                status: "failed".to_owned(),
                failure_code: Some("nonzero_exit".to_owned()),
            },
        ];
        let stage = ReasoningStageReport {
            command: "orchestrate".to_owned(),
            mode: "execute".to_owned(),
            request_count: 1,
            reports: vec![ReasoningAskReport {
                command: "clankers".to_owned(),
                mode: "execute".to_owned(),
                purpose: remora_core::HermesPurpose::ReviewDiff,
                status: "failed: invalid policy reasoning_cli.timeout: reasoning command timed out".to_owned(),
                raw_response: None,
                validated_summary: None,
                typed_response: None,
                attempts: attempts.clone(),
                accepted_attempt_index: None,
            }],
        };
        let report_path = state_dir.join("review-hermes-report.json");
        write_json_file(&report_path, &stage)?;

        let path = failed_review_reasoning_report_path(&state_dir);
        assert_eq!(path.as_deref(), Some(report_path.to_string_lossy().as_ref()));
        let Some(path) = path else {
            return Ok(());
        };
        let (projected_attempts, accepted_attempt_index) = review_schedule_reasoning_projection(&path)?;
        assert_eq!(projected_attempts, attempts);
        assert_eq!(accepted_attempt_index, None);
        assert!(fail_closed_on_reasoning_stage_failure(&stage).is_err());
        Ok(())
    }

    #[test]
    fn review_schedule_summarize_reads_latest_index_rollup() -> Result<()> {
        let state_dir = test_temp_path("remora-review-schedule-summarize");
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&state_dir).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test.state_dir",
            reason: error.to_string(),
        })?;
        let schedule_path = state_dir.join("review-schedule-report.json");
        let rollup_path = state_dir.join("review-schedule-rollup.json");
        let index_path = state_dir.join("review-schedule-index.json");
        let rollup = ReviewScheduleRollupReport {
            command: "review-schedule-rollup".to_owned(),
            mode: "execute".to_owned(),
            state_dir: state_dir.display().to_string(),
            schedule_report_path: schedule_path.display().to_string(),
            run_count: 2,
            planned_count: 0,
            ok_count: 1,
            failed_count: 1,
            skipped_count: 0,
            failure_code_counts: vec![ReviewScheduleFailureCodeCount {
                failure_code: ReviewScheduleFailureCode::ChildReviewFailure,
                count: 1,
            }],
            dashboard_count: 1,
            finding_count: 3,
            effect_count: 4,
            escalation_note_count: 1,
            escalation_reason_code_counts: vec![ReviewEscalationReasonCodeCount {
                reason_code: ReviewEscalationReasonCode::UnanchoredInlineComment,
                count: 1,
            }],
            total_anchor_count: 5,
            left_anchor_count: 2,
            right_anchor_count: 3,
            files_with_anchors: 2,
            posted_comment_count: 1,
            routing_reason_code_counts: vec![ReviewCommentRoutingReasonCodeCount {
                routing_reason_code: ReviewCommentRoutingReasonCode::InlinePosted,
                count: 1,
            }],
            reasoning_attempt_count: 3,
            reasoning_primary_attempt_count: 2,
            reasoning_fallback_attempt_count: 1,
            reasoning_accepted_primary_count: 1,
            reasoning_accepted_fallback_count: 0,
            reasoning_primary_profile_counts: vec![ReasoningProfileCount {
                profile: "qwen36_local".to_owned(),
                count: 1,
            }],
            reasoning_fallback_profile_counts: vec![ReasoningProfileCount {
                profile: "openai_codex".to_owned(),
                count: 1,
            }],
            reasoning_accepted_profile_counts: vec![ReasoningProfileCount {
                profile: "qwen36_local".to_owned(),
                count: 1,
            }],
            reasoning_failed_attempt_profile_counts: vec![ReasoningProfileCount {
                profile: "openai_codex".to_owned(),
                count: 1,
            }],
        };
        let index = ReviewScheduleIndexReport {
            command: "review-schedule-index".to_owned(),
            state_dir: state_dir.display().to_string(),
            latest_schedule_report_path: schedule_path.display().to_string(),
            latest_rollup_report_path: rollup_path.display().to_string(),
            retained_rollups: vec![ReviewScheduleIndexEntry {
                schedule_report_path: schedule_path.display().to_string(),
                rollup_report_path: rollup_path.display().to_string(),
            }],
        };
        write_json_file(&rollup_path, &rollup)?;
        write_json_file(&index_path, &index)?;
        let output = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let summary: ReviewScheduleSummaryReport =
            serde_json::from_str(&output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.summary_json",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(summary.command, "review-schedule summarize");
        assert_eq!(summary.ok_count, 1);
        assert_eq!(summary.failed_count, 1);
        assert_eq!(summary.finding_count, 3);
        let failure_count = summary
            .failure_code_counts
            .iter()
            .find(|count| count.failure_code == ReviewScheduleFailureCode::ChildReviewFailure)
            .ok_or_else(|| remora_core::Error::InvalidPolicy {
                field: "test.failure_code_counts",
                reason: "expected child review failure count".to_owned(),
            })?;
        assert_eq!(failure_count.count, 1);
        assert_eq!(summary.total_anchor_count, 5);
        assert_eq!(summary.retained_rollup_count, 1);
        assert_eq!(summary.reasoning_attempt_count, 3);
        assert_eq!(summary.reasoning_primary_attempt_count, 2);
        assert_eq!(summary.reasoning_fallback_attempt_count, 1);
        assert_eq!(summary.reasoning_accepted_primary_count, 1);
        assert_eq!(summary.reasoning_accepted_fallback_count, 0);
        assert!(summary
            .reasoning_primary_profile_counts
            .iter()
            .any(|count| count.profile == "qwen36_local" && count.count == 1));
        assert!(summary
            .reasoning_fallback_profile_counts
            .iter()
            .any(|count| count.profile == "openai_codex" && count.count == 1));
        assert!(summary
            .reasoning_accepted_profile_counts
            .iter()
            .any(|count| count.profile == "qwen36_local" && count.count == 1));
        assert!(summary
            .reasoning_failed_attempt_profile_counts
            .iter()
            .any(|count| count.profile == "openai_codex" && count.count == 1));
        assert!(output.contains("\"routing_reason_code\": \"inline_posted\""));
        let text_output = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--format",
            "text",
        ]))?;
        assert!(text_output.contains("review-schedule execute"));
        assert!(text_output.contains("failed=1"));
        assert!(text_output.contains("reasoning_attempts=3"));
        assert!(text_output.contains("reasoning_primary_attempts=2"));
        assert!(text_output.contains("reasoning_fallback_attempts=1"));
        assert!(text_output.contains("reasoning_accepted_primary=1"));
        assert!(text_output.contains("reasoning_accepted_fallback=0"));
        assert!(text_output.contains("primary_profiles=1"));
        assert!(text_output.contains("fallback_profiles=1"));
        assert!(text_output.contains("accepted_profiles=1"));
        assert!(text_output.contains("failed_attempt_profiles=1"));
        let failed_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--fail-on",
            "failed",
        ]));
        assert!(matches!(
            failed_result,
            Err(remora_core::Error::InvalidPolicy {
                field: "review_schedule.summarize.fail_on",
                ..
            })
        ));
        let child_failure_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--fail-on",
            "provider_failure,child_review_failure",
        ]));
        assert!(matches!(
            child_failure_result,
            Err(remora_core::Error::InvalidPolicy {
                field: "review_schedule.summarize.fail_on",
                ..
            })
        ));
        let provider_only_output = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--fail-on",
            "provider_failure",
        ]))?;
        assert!(provider_only_output.contains("\"failed_count\": 1"));
        let status_output = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let status: ReviewScheduleStatusReport =
            serde_json::from_str(&status_output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.status_json",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(status.command, "review-schedule status");
        assert_eq!(status.health, "degraded");
        assert!(!status.alerting);
        assert_eq!(status.failed_count, 1);
        assert_eq!(status.pre_run_failure_count, 0);
        assert_eq!(status.reasoning_attempt_count, 3);
        assert_eq!(status.reasoning_primary_attempt_count, 2);
        assert_eq!(status.reasoning_fallback_attempt_count, 1);
        assert_eq!(status.reasoning_accepted_primary_count, 1);
        assert_eq!(status.reasoning_accepted_fallback_count, 0);
        assert!(status
            .reasoning_primary_profile_counts
            .iter()
            .any(|count| count.profile == "qwen36_local" && count.count == 1));
        assert!(status
            .reasoning_fallback_profile_counts
            .iter()
            .any(|count| count.profile == "openai_codex" && count.count == 1));
        assert!(status
            .reasoning_accepted_profile_counts
            .iter()
            .any(|count| count.profile == "qwen36_local" && count.count == 1));
        assert!(status
            .reasoning_failed_attempt_profile_counts
            .iter()
            .any(|count| count.profile == "openai_codex" && count.count == 1));
        assert_eq!(status.fail_on_selector_count, 0);
        let alert_status_result = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &state_dir.display().to_string(),
            "--fail-on",
            "child_review_failure",
        ]));
        assert!(matches!(
            alert_status_result,
            Err(remora_core::Error::InvalidPolicy {
                field: "review_schedule.status.fail_on",
                ..
            })
        ));
        let last_status_path = state_dir.join(REVIEW_SCHEDULE_LAST_STATUS_FILE);
        let last_status: ReviewScheduleLastStatusReport = read_json_file(&last_status_path)?;
        assert_eq!(last_status.command, "review-schedule last-status");
        assert_eq!(last_status.health, "alert");
        assert!(last_status.alerting);
        assert_eq!(last_status.fail_on_selector_count, 1);
        assert_eq!(last_status.matched_selector_count, 1);
        assert_eq!(last_status.failed_count, 1);
        assert_eq!(last_status.pre_run_failure_count, 0);
        assert_eq!(last_status.reasoning_attempt_count, 3);
        assert_eq!(last_status.reasoning_primary_attempt_count, 2);
        assert_eq!(last_status.reasoning_fallback_attempt_count, 1);
        assert_eq!(last_status.reasoning_accepted_primary_count, 1);
        assert_eq!(last_status.reasoning_accepted_fallback_count, 0);
        assert!(last_status
            .reasoning_primary_profile_counts
            .iter()
            .any(|count| count.profile == "qwen36_local" && count.count == 1));
        assert!(last_status
            .reasoning_fallback_profile_counts
            .iter()
            .any(|count| count.profile == "openai_codex" && count.count == 1));
        assert!(
            last_status
                .fail_on_selectors
                .iter()
                .any(|selector| selector == "child_review_failure")
        );
        assert!(
            last_status
                .matched_selectors
                .iter()
                .any(|selector| selector == "child_review_failure")
        );
        let text_status_output = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &state_dir.display().to_string(),
            "--format",
            "text",
        ]))?;
        assert!(text_status_output.contains("review-schedule status"));
        assert!(text_status_output.contains("health=degraded"));
        assert!(text_status_output.contains("alerting=false"));
        assert!(text_status_output.contains("pre_run_failures=0"));
        assert!(text_status_output.contains("reasoning_attempts=3"));
        assert!(text_status_output.contains("reasoning_primary_attempts=2"));
        assert!(text_status_output.contains("reasoning_fallback_attempts=1"));
        assert!(text_status_output.contains("reasoning_accepted_primary=1"));
        assert!(text_status_output.contains("reasoning_accepted_fallback=0"));
        assert!(text_status_output.contains("primary_profiles=1"));
        assert!(text_status_output.contains("fallback_profiles=1"));
        assert!(text_status_output.contains("accepted_profiles=1"));
        assert!(text_status_output.contains("failed_attempt_profiles=1"));
        let mut default_fail_on_config = sample_schedule_config();
        default_fail_on_config.schedule.summary_fail_on = vec!["child_review_failure".to_owned()];
        let config_path = write_temp_json(
            "remora-cli-review-schedule-summary-fail-on-config.json",
            &default_fail_on_config,
        )?;
        let configured_failure_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--config",
            &config_path.display().to_string(),
        ]));
        assert!(matches!(
            configured_failure_result,
            Err(remora_core::Error::InvalidPolicy {
                field: "review_schedule.summarize.fail_on",
                ..
            })
        ));
        let configured_status_result = run_cli(&string_args(&[
            "review-schedule",
            "status",
            "--state-dir",
            &state_dir.display().to_string(),
            "--config",
            &config_path.display().to_string(),
        ]));
        assert!(matches!(
            configured_status_result,
            Err(remora_core::Error::InvalidPolicy {
                field: "review_schedule.status.fail_on",
                ..
            })
        ));
        let configured_override_output = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--fail-on",
            "provider_failure",
        ]))?;
        assert!(configured_override_output.contains("\"failed_count\": 1"));
        default_fail_on_config
            .schedule
            .repositories
            .get_mut(0)
            .ok_or(remora_core::Error::InvalidPolicy {
                field: "test_config",
                reason: "missing scheduled repository".to_owned(),
            })?
            .summary_fail_on = vec!["child_review_failure".to_owned()];
        default_fail_on_config.schedule.summary_fail_on = Vec::new();
        let repo_config_path = write_temp_json(
            "remora-cli-review-schedule-repo-summary-fail-on-config.json",
            &default_fail_on_config,
        )?;
        let repo_configured_failure_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--config",
            &repo_config_path.display().to_string(),
        ]));
        assert!(matches!(
            repo_configured_failure_result,
            Err(remora_core::Error::InvalidPolicy {
                field: "review_schedule.summarize.fail_on",
                ..
            })
        ));
        default_fail_on_config
            .schedule
            .repositories
            .get_mut(0)
            .ok_or(remora_core::Error::InvalidPolicy {
                field: "test_config",
                reason: "missing scheduled repository".to_owned(),
            })?
            .summary_fail_on = vec!["unknown".to_owned()];
        let invalid_config_path = write_temp_json(
            "remora-cli-review-schedule-invalid-summary-fail-on-config.json",
            &default_fail_on_config,
        )?;
        let invalid_config_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--config",
            &invalid_config_path.display().to_string(),
        ]));
        assert!(matches!(
            invalid_config_result,
            Err(remora_core::Error::InvalidPolicy {
                field: "schedule.repositories.summary_fail_on",
                ..
            })
        ));
        let invalid_fail_on_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
            "--fail-on",
            "unknown",
        ]));
        assert!(matches!(
            invalid_fail_on_result,
            Err(remora_core::Error::InvalidPolicy {
                field: "review_schedule.summarize.fail_on",
                ..
            })
        ));
        let missing_dir = state_dir.join("missing");
        let missing_result = run_cli(&string_args(&[
            "review-schedule",
            "summarize",
            "--state-dir",
            &missing_dir.display().to_string(),
        ]));
        assert!(missing_result.is_err());
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn review_orchestrate_rejects_conflicting_input_sources() -> Result<()> {
        let input_path = write_temp_json(
            "remora-cli-review-orchestrate-conflict-input.json",
            &sample_review_input(),
        )?;
        let config_path = write_temp_json(
            "remora-cli-review-orchestrate-conflict-config.json",
            &sample_operator_config(),
        )?;
        let state_dir = test_temp_path("remora-review-orchestrate-conflict");
        let result = run_cli(&string_args(&[
            "review-orchestrate",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--input",
            &input_path.display().to_string(),
            "--change-request",
            "7",
        ]));
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);
        assert!(matches!(
            result,
            Err(remora_core::Error::InvalidPolicy {
                field: "review_orchestrate.input_source",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_fetch_requires_config() -> Result<()> {
        let result = run_cli(&string_args(&["review-fetch", "--change-request", "7"]));
        assert!(matches!(
            result,
            Err(remora_core::Error::InvalidPolicy {
                field: "--config",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_fetch_validates_before_provider_request() -> Result<()> {
        let config_path = write_temp_json(
            "remora-cli-review-fetch-token-config.json",
            &sample_enabled_publication_config(),
        )?;
        let result = run_cli(&string_args(&[
            "review-fetch",
            "--config",
            &config_path.display().to_string(),
            "--change-request",
            "7",
            "--observed-at-unix-ms",
            "42",
        ]));
        let _ = fs::remove_file(&config_path);

        assert!(matches!(
            result,
            Err(remora_core::Error::InvalidPolicy {
                field: "forgejo.token.env",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn review_rejects_conflicting_modes() -> Result<()> {
        let path = write_temp_json(
            "remora-cli-review-mode-input.json",
            &sample_review_input(),
        )?;
        let result = run_cli(&string_args(&[
            "review",
            "--input",
            &path.display().to_string(),
            "--dry-run",
            "--publish-dry-run",
        ]));
        let _ = fs::remove_file(&path);

        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn reasoning_dry_run_validates_request_without_invoking_cli() -> Result<()> {
        let path = write_temp_json(
            "remora-cli-reasoning-request.json",
            &sample_reasoning_request(),
        )?;
        let args = string_args(&[
            "reasoning",
            "--request",
            &path.display().to_string(),
            "--dry-run",
            "--binary",
            "definitely-not-invoked-clankers",
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&path);

        assert!(output.contains("\"command\": \"clankers\""));
        assert!(output.contains("\"mode\": \"dry-run\""));
        assert!(output.contains("clankers was not invoked"));
        assert!(output.contains("\"typed_response\": null"));
        Ok(())
    }

    #[test]
    fn reasoning_dry_run_reports_selected_clankers_profile_without_invoking_cli() -> Result<()> {
        let path = write_temp_json(
            "remora-cli-clankers-request.json",
            &sample_reasoning_request(),
        )?;
        let args = string_args(&[
            "reasoning",
            "--request",
            &path.display().to_string(),
            "--dry-run",
            "--cli",
            "clankers",
            "--binary",
            "./clankers",
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&path);

        assert!(output.contains("\"command\": \"clankers\""));
        assert!(output.contains("clankers was not invoked"));
        assert!(output.contains("\"typed_response\": null"));
        Ok(())
    }

    #[test]
    fn reasoning_cli_config_keeps_config_defaults_without_override_flags() -> Result<()> {
        let mut policy = default_reasoning_policy();
        policy.cli = "clankers".to_owned();
        policy.binary = "./clankers".to_owned();
        policy.model = Some("model-a".to_owned());
        policy.provider = Some("provider-a".to_owned());
        policy.toolsets = Some("search".to_owned());
        policy.timeout_secs = Some(45);
        policy.max_stdout_bytes = Some(4096);
        policy.max_stderr_bytes = Some(2048);
        let args = string_args(&[]);
        let options = parse_options(&args)?;

        let config = reasoning_cli_config_from_options(
            &options,
            RunBounds::conservative_default(),
            Some(&policy),
        )?;

        assert_eq!(config.binary, "./clankers");
        assert_eq!(config.command_template.name, "clankers");
        assert_eq!(config.model.as_deref(), Some("model-a"));
        assert_eq!(config.provider.as_deref(), Some("provider-a"));
        assert_eq!(config.toolsets.as_deref(), Some("search"));
        assert_eq!(config.timeout_secs, 45);
        assert_eq!(config.max_stdout_bytes, 4096);
        assert_eq!(config.max_stderr_bytes, 2048);
        Ok(())
    }

    #[test]
    fn reasoning_cli_config_override_flags_do_not_mutate_policy_defaults() -> Result<()> {
        let mut policy = default_reasoning_policy();
        policy.cli = "clankers".to_owned();
        policy.binary = "./clankers".to_owned();
        policy.model = Some("model-a".to_owned());
        let override_cli = "clankers";
        let override_binary = "custom-clankers";
        let args = string_args(&[
            "--cli",
            override_cli,
            "--binary",
            override_binary,
            "--model",
            "model-b",
        ]);
        let options = parse_options(&args)?;

        let config = reasoning_cli_config_from_options(
            &options,
            RunBounds::conservative_default(),
            Some(&policy),
        )?;

        assert_eq!(config.binary, override_binary);
        assert_eq!(config.command_template.name, override_cli);
        assert_eq!(config.model.as_deref(), Some("model-b"));
        assert_eq!(policy.cli, "clankers");
        assert_eq!(policy.binary, "./clankers");
        assert_eq!(policy.model.as_deref(), Some("model-a"));
        Ok(())
    }

    #[test]
    fn legacy_hermes_alias_uses_clankers_profile_from_config_without_flags() -> Result<()> {
        let request_path = write_temp_json(
            "remora-cli-clankers-config-request.json",
            &sample_reasoning_request(),
        )?;
        let mut operator_config = sample_operator_config();
        operator_config.reasoning.cli = "clankers".to_owned();
        operator_config.reasoning.binary = "./clankers".to_owned();
        let config_path = write_temp_json("remora-cli-clankers-config.json", &operator_config)?;
        let args = string_args(&[
            "hermes",
            "--request",
            &request_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&request_path);
        let _ = fs::remove_file(&config_path);

        assert!(output.contains("\"command\": \"clankers\""));
        assert!(output.contains("clankers was not invoked"));
        Ok(())
    }

    #[test]
    fn reasoning_cli_flags_override_configured_reasoning_profile() -> Result<()> {
        let request_path = write_temp_json(
            "remora-cli-reasoning-override-request.json",
            &sample_reasoning_request(),
        )?;
        let mut operator_config = sample_operator_config();
        operator_config.reasoning.cli = "clankers".to_owned();
        operator_config.reasoning.binary = "./clankers".to_owned();
        let override_cli = "clankers";
        let override_binary = "custom-clankers";
        let expected_status = "clankers was not invoked";
        let config_path = write_temp_json(
            "remora-cli-reasoning-override-config.json",
            &operator_config,
        )?;
        let args = string_args(&[
            "reasoning",
            "--request",
            &request_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
            "--cli",
            override_cli,
            "--binary",
            override_binary,
        ]);

        let output = run_cli(&args)?;
        let _ = fs::remove_file(&request_path);
        let _ = fs::remove_file(&config_path);

        assert!(output.contains(&format!("\"command\": \"{override_cli}\"")));
        assert!(output.contains(expected_status));
        Ok(())
    }

    #[test]
    fn reasoning_requires_exactly_one_mode() -> Result<()> {
        let path = write_temp_json(
            "remora-cli-reasoning-mode-request.json",
            &sample_reasoning_request(),
        )?;
        let missing = run_cli(&string_args(&[
            "reasoning",
            "--request",
            &path.display().to_string(),
        ]));
        let both = run_cli(&string_args(&[
            "reasoning",
            "--request",
            &path.display().to_string(),
            "--dry-run",
            "--execute",
        ]));
        let _ = fs::remove_file(&path);

        assert!(missing.is_err());
        assert!(both.is_err());
        Ok(())
    }

    #[test]
    fn reasoning_rejects_oversized_request_context() -> Result<()> {
        let mut request = sample_reasoning_request();
        request.context = "abcdef".to_owned();
        request.max_context_bytes = 5;
        let path = write_temp_json("remora-cli-reasoning-oversized-request.json", &request)?;
        let args = string_args(&[
            "reasoning",
            "--request",
            &path.display().to_string(),
            "--dry-run",
        ]);

        let output = run_cli(&args);
        let _ = fs::remove_file(&path);

        assert!(matches!(
            output,
            Err(remora_core::Error::BoundExceeded {
                field: "hermes_request.context_bytes",
                actual: 6,
                max: 5,
            })
        ));
        Ok(())
    }

    #[test]
    fn scan_discovers_cargo_manifest() -> Result<()> {
        let root = test_temp_path("remora-cli-scan");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\nserde = \"1\"\n",
        )
        .map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let args = string_args(&["scan", "--root", &root.display().to_string()]);
        let output = run_cli(&args)?;
        let _ = fs::remove_dir_all(&root);
        assert!(output.contains("manifest_count"));
        assert!(output.contains("serde"));
        Ok(())
    }

    #[test]
    fn cargo_scan_candidate_aggregation_classifies_latest_versions() -> Result<()> {
        let manifests = vec![remora_core::ManifestObservation {
            ecosystem: Ecosystem::Cargo,
            manifest_path: "Cargo.toml".to_owned(),
            lockfile_path: None,
            dependencies: vec![
                remora_core::DependencyDeclaration {
                    name: remora_core::DependencyName {
                        value: "snafu".to_owned(),
                    },
                    current_version: VersionText {
                        value: "0.8.9".to_owned(),
                    },
                },
                remora_core::DependencyDeclaration {
                    name: remora_core::DependencyName {
                        value: "serde".to_owned(),
                    },
                    current_version: VersionText {
                        value: "1.0.200".to_owned(),
                    },
                },
            ],
            diagnostics: Vec::new(),
        }];
        let latest_versions = BTreeMap::from([
            ("snafu".to_owned(), "0.9.0".to_owned()),
            ("serde".to_owned(), "1.0.228".to_owned()),
        ]);

        let locked_versions = BTreeMap::new();
        let candidates = cargo_update_candidates_from_latest_versions(
            &manifests,
            &latest_versions,
            &locked_versions,
            8,
        )?;

        assert_eq!(candidates.len(), 2);
        assert!(candidates.iter().any(|candidate| {
            candidate.dependency.value == "snafu"
                && candidate.update_kind == UpdateKind::Major
                && candidate.risk == RiskLevel::High
        }));
        assert!(candidates.iter().any(|candidate| {
            candidate.dependency.value == "serde"
                && candidate.update_kind == UpdateKind::Patch
                && candidate.risk == RiskLevel::Low
        }));
        Ok(())
    }

    #[test]
    fn cargo_scan_candidate_aggregation_enforces_candidate_bound() {
        let manifests = vec![remora_core::ManifestObservation {
            ecosystem: Ecosystem::Cargo,
            manifest_path: "Cargo.toml".to_owned(),
            lockfile_path: None,
            dependencies: vec![
                remora_core::DependencyDeclaration {
                    name: remora_core::DependencyName {
                        value: "alpha".to_owned(),
                    },
                    current_version: VersionText {
                        value: "1.0.0".to_owned(),
                    },
                },
                remora_core::DependencyDeclaration {
                    name: remora_core::DependencyName {
                        value: "beta".to_owned(),
                    },
                    current_version: VersionText {
                        value: "1.0.0".to_owned(),
                    },
                },
            ],
            diagnostics: Vec::new(),
        }];
        let latest_versions = BTreeMap::from([
            ("alpha".to_owned(), "1.0.1".to_owned()),
            ("beta".to_owned(), "1.0.1".to_owned()),
        ]);

        let locked_versions = BTreeMap::new();
        let result =
            cargo_update_candidates_from_latest_versions(&manifests, &latest_versions, &locked_versions, 1);

        assert!(matches!(
            result,
            Err(remora_core::Error::BoundExceeded {
                field: "cargo_update_candidate_count",
                ..
            })
        ));
    }

    #[test]
    fn cargo_scan_candidate_aggregation_uses_lockfile_versions_to_skip_noops() -> Result<()> {
        let manifests = vec![remora_core::ManifestObservation {
            ecosystem: Ecosystem::Cargo,
            manifest_path: "Cargo.toml".to_owned(),
            lockfile_path: None,
            dependencies: vec![
                remora_core::DependencyDeclaration {
                    name: remora_core::DependencyName {
                        value: "serde".to_owned(),
                    },
                    current_version: VersionText {
                        value: "1".to_owned(),
                    },
                },
                remora_core::DependencyDeclaration {
                    name: remora_core::DependencyName {
                        value: "ureq".to_owned(),
                    },
                    current_version: VersionText {
                        value: "2".to_owned(),
                    },
                },
            ],
            diagnostics: Vec::new(),
        }];
        let latest_versions = BTreeMap::from([
            ("serde".to_owned(), "1.0.228".to_owned()),
            ("ureq".to_owned(), "3.3.0".to_owned()),
        ]);
        let locked_versions = parse_cargo_lock_versions(
            r#"
[[package]]
name = "serde"
version = "1.0.228"

[[package]]
name = "ureq"
version = "2.12.1"
"#,
        );

        let candidates = cargo_update_candidates_from_latest_versions(
            &manifests,
            &latest_versions,
            &locked_versions,
            4,
        )?;

        assert_eq!(candidates.len(), 1);
        let candidate = candidates.first().ok_or(remora_core::Error::InvalidPolicy {
            field: "test.cargo_candidate",
            reason: "expected ureq candidate".to_owned(),
        })?;
        assert_eq!(candidate.dependency.value, "ureq");
        assert_eq!(candidate.current_version.value, "2.12.1");
        assert_eq!(candidate.update_kind, UpdateKind::Major);
        Ok(())
    }

    #[test]
    fn plan_from_scan_selects_lowest_risk_bounded_candidate() -> Result<()> {
        let path = test_temp_path("remora-cli-plan-from-scan.json");
        let mut major = sample_major_candidate();
        major.dependency.value = "snafu".to_owned();
        major.current_version.value = "0.8.9".to_owned();
        major.target_version.value = "0.9.0".to_owned();
        let scan = ScanReport {
            command: "scan".to_owned(),
            root: ".".to_owned(),
            manifest_count: 0,
            manifests: Vec::new(),
            update_candidate_count: 2,
            update_candidates: vec![major, sample_candidate()],
        };
        write_json_file(&path, &scan)?;

        let output = run_cli(&string_args(&[
            "plan-from-scan",
            "--scan",
            &path.display().to_string(),
            "--max-selected-candidates",
            "1",
            "--observed-at-unix-ms",
            "1",
        ]))?;
        let _ = fs::remove_file(&path);
        let plan: remora_core::UpdatePlan = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.plan_from_scan_output",
                reason: error.to_string(),
            }
        })?;

        assert_eq!(plan.groups.len(), 1);
        let group = plan.groups.first().ok_or(remora_core::Error::InvalidPolicy {
            field: "test.plan_from_scan_group",
            reason: "expected selected update group".to_owned(),
        })?;
        assert_eq!(group.updates.len(), 1);
        let update = group.updates.first().ok_or(remora_core::Error::InvalidPolicy {
            field: "test.plan_from_scan_update",
            reason: "expected selected update".to_owned(),
        })?;
        assert_eq!(update.dependency.value, "serde");
        assert_eq!(update.update_kind, UpdateKind::Patch);
        Ok(())
    }

    #[test]
    fn plan_from_scan_can_skip_major_risk_review_for_execution_dogfood() -> Result<()> {
        let path = test_temp_path("remora-cli-plan-from-scan-skip-major-risk.json");
        let scan = ScanReport {
            command: "scan".to_owned(),
            root: ".".to_owned(),
            manifest_count: 0,
            manifests: Vec::new(),
            update_candidate_count: 1,
            update_candidates: vec![sample_major_candidate()],
        };
        write_json_file(&path, &scan)?;

        let output = run_cli(&string_args(&[
            "plan-from-scan",
            "--scan",
            &path.display().to_string(),
            "--skip-major-risk-review",
            "--observed-at-unix-ms",
            "1",
        ]))?;
        let _ = fs::remove_file(&path);
        let plan: remora_core::UpdatePlan = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.plan_from_scan_skip_major_output",
                reason: error.to_string(),
            }
        })?;

        let group = plan.groups.first().ok_or(remora_core::Error::InvalidPolicy {
            field: "test.plan_from_scan_skip_major_group",
            reason: "expected selected update group".to_owned(),
        })?;
        assert!(!group.requires_human_review);
        assert!(
            !plan
                .effects
                .iter()
                .any(|effect| matches!(effect, remora_core::Effect::AskHermes { .. }))
        );
        Ok(())
    }

    #[test]
    fn plan_from_scan_rejects_empty_candidate_reports() -> Result<()> {
        let path = test_temp_path("remora-cli-plan-from-scan-empty.json");
        let scan = ScanReport {
            command: "scan".to_owned(),
            root: ".".to_owned(),
            manifest_count: 0,
            manifests: Vec::new(),
            update_candidate_count: 0,
            update_candidates: Vec::new(),
        };
        write_json_file(&path, &scan)?;

        let output = run_cli(&string_args(&[
            "plan-from-scan",
            "--scan",
            &path.display().to_string(),
        ]));
        let _ = fs::remove_file(&path);

        assert!(matches!(
            output,
            Err(remora_core::Error::InvalidPolicy {
                field: "scan.update_candidates",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn scan_discovers_nix_flake_manifest() -> Result<()> {
        let root = test_temp_path("remora-cli-scan-nix");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        fs::write(root.join("flake.nix"), "{}\n").map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        fs::write(
            root.join("flake.lock"),
            r#"{"nodes":{"root":{},"nixpkgs":{"locked":{"rev":"0123456789abcdef0123456789abcdef01234567"}}},"root":"root","version":7}"#,
        )
        .map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let args = string_args(&["scan", "--root", &root.display().to_string()]);
        let output = run_cli(&args)?;
        let _ = fs::remove_dir_all(&root);
        assert!(output.contains("flake.nix"));
        assert!(output.contains("nixpkgs"));
        assert!(output.contains("Nix"));
        Ok(())
    }

    #[test]
    fn plan_rejects_missing_input() {
        let error = run_cli(&string_args(&["plan"]));
        assert!(error.is_err());
    }

    #[test]
    fn apply_requires_explicit_mode() -> Result<()> {
        let temp_path = test_temp_path("remora-cli-apply-plan.json");
        let input = remora_core::UpdatePlan {
            repository: default_repository(),
            groups: Vec::new(),
            effects: Vec::new(),
        };
        let json = to_json(&input)?;
        fs::write(&temp_path, json).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let args = string_args(&["apply", "--plan", &temp_path.display().to_string()]);
        let error = run_cli(&args);
        let _ = fs::remove_file(&temp_path);
        assert!(error.is_err());
        Ok(())
    }

    #[test]
    fn apply_rejects_push_remote_without_execute_isolation() -> Result<()> {
        let temp_path = test_temp_path("remora-cli-apply-push-plan.json");
        let input = remora_core::UpdatePlan {
            repository: default_repository(),
            groups: Vec::new(),
            effects: Vec::new(),
        };
        fs::write(&temp_path, to_json(&input)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "apply",
            "--plan",
            &temp_path.display().to_string(),
            "--dry-run",
            "--push-remote",
            "origin",
        ]);
        let error = run_cli(&args);
        let _ = fs::remove_file(&temp_path);
        assert!(error.is_err());
        Ok(())
    }

    #[test]
    fn orchestrate_dry_run_persists_stage_artifacts() -> Result<()> {
        let root = test_temp_path("remora-cli-orchestrate-root");
        let state_dir = test_temp_path("remora-cli-orchestrate-state");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let plan_input_path = root.join("plan-input.json");
        let config_path = root.join("config.json");
        fs::write(&plan_input_path, to_json(&sample_plan_input_file())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        fs::write(&config_path, to_json(&sample_operator_config())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "orchestrate",
            "--plan-input",
            &plan_input_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--root",
            &root.display().to_string(),
            "--dry-run",
        ]);

        let output = run_cli(&args)?;

        assert!(output.contains("\"command\": \"orchestrate\""));
        assert!(output.contains("\"stage_count\": 2"));
        assert!(state_dir.join("plan.json").exists());
        assert!(state_dir.join("apply-report.json").exists());
        assert!(state_dir.join("orchestration-report.json").exists());
        assert!(!state_dir.join("publish-report.json").exists());
        let persisted_apply =
            fs::read_to_string(state_dir.join("apply-report.json")).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test_file",
                    reason: error.to_string(),
                }
            })?;
        assert!(persisted_apply.contains("\"mode\": \"dry-run\""));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn orchestrate_reasoning_dry_run_persists_request_and_report_artifacts() -> Result<()> {
        let root = test_temp_path("remora-cli-orchestrate-hermes-root");
        let state_dir = test_temp_path("remora-cli-orchestrate-hermes-state");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let plan_input_path = root.join("plan-input.json");
        let config_path = root.join("config.json");
        let mut input = sample_plan_input_file();
        input.candidates = vec![sample_major_candidate()];
        fs::write(&plan_input_path, to_json(&input)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        fs::write(&config_path, to_json(&sample_operator_config())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "orchestrate",
            "--plan-input",
            &plan_input_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--root",
            &root.display().to_string(),
            "--dry-run",
            "--hermes-dry-run",
            "--binary",
            "definitely-not-invoked-hermes",
        ]);

        let output = run_cli(&args)?;

        assert!(output.contains("\"stage_count\": 4"));
        assert!(state_dir.join("hermes-requests.json").exists());
        assert!(state_dir.join("hermes-report.json").exists());
        let requests =
            fs::read_to_string(state_dir.join("hermes-requests.json")).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test_file",
                    reason: error.to_string(),
                }
            })?;
        let report = fs::read_to_string(state_dir.join("hermes-report.json")).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        assert!(requests.contains("\"request_count\": 1"));
        assert!(requests.contains("\"AssessUpdateRisk\""));
        assert!(report.contains("\"mode\": \"dry-run\""));
        assert!(report.contains("clankers was not invoked"));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn orchestrate_rejects_conflicting_reasoning_stage_modes() -> Result<()> {
        let root = test_temp_path("remora-cli-orchestrate-hermes-mode-root");
        let state_dir = test_temp_path("remora-cli-orchestrate-hermes-mode-state");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let plan_input_path = root.join("plan-input.json");
        let config_path = root.join("config.json");
        fs::write(&plan_input_path, to_json(&sample_plan_input_file())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        fs::write(&config_path, to_json(&sample_operator_config())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "orchestrate",
            "--plan-input",
            &plan_input_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--root",
            &root.display().to_string(),
            "--dry-run",
            "--reasoning-dry-run",
            "--reasoning-execute",
        ]);

        let output = run_cli(&args);
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        assert!(matches!(
            output,
            Err(remora_core::Error::InvalidPolicy {
                field: "reasoning_stage_mode",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn orchestrate_rejects_publish_stage_without_execute_apply() -> Result<()> {
        let root = test_temp_path("remora-cli-orchestrate-publish-root");
        let state_dir = test_temp_path("remora-cli-orchestrate-publish-state");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let plan_input_path = root.join("plan-input.json");
        let config_path = root.join("config.json");
        fs::write(&plan_input_path, to_json(&sample_plan_input_file())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        fs::write(&config_path, to_json(&sample_enabled_publication_config())?).map_err(
            |error| remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            },
        )?;
        let args = string_args(&[
            "orchestrate",
            "--plan-input",
            &plan_input_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--root",
            &root.display().to_string(),
            "--dry-run",
            "--publish-dry-run",
        ]);

        let error = run_cli(&args)
            .err()
            .ok_or_else(|| remora_core::Error::InvalidPolicy {
                field: "test_orchestrate",
                reason: "expected publish stage without execute apply to fail".to_owned(),
            })?;

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        assert_eq!(
            error,
            remora_core::Error::InvalidPolicy {
                field: "publish_stage_mode",
                reason:
                    "publish stages require orchestrate --execute so guarded apply evidence exists"
                        .to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn config_validates_exported_operator_policy() -> Result<()> {
        let temp_path = test_temp_path("remora-cli-config.json");
        let json = to_json(&sample_operator_config())?;
        fs::write(&temp_path, json).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let args = string_args(&["config", "--input", &temp_path.display().to_string()]);
        let output = run_cli(&args)?;
        let _ = fs::remove_file(&temp_path);
        assert!(output.contains("min_confidence_to_comment"));
        assert!(output.contains("max_updates_per_change_request"));
        Ok(())
    }

    #[test]
    fn config_rejects_unknown_reasoning_cli_profile() -> Result<()> {
        let mut config = sample_operator_config();
        config.reasoning.cli = "ambient-shell".to_owned();

        let result = validate_operator_config(&config);

        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn config_rejects_unbounded_review_confidence() -> Result<()> {
        let temp_path = test_temp_path("remora-cli-bad-config.json");
        let mut config = sample_operator_config();
        config.review.min_confidence_to_comment = 101;
        let json = to_json(&config)?;
        fs::write(&temp_path, json).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let args = string_args(&["config", "--input", &temp_path.display().to_string()]);
        let error = run_cli(&args);
        let _ = fs::remove_file(&temp_path);
        assert!(error.is_err());
        Ok(())
    }

    #[test]
    fn config_accepts_explicit_forgejo_publication() -> Result<()> {
        let mut config = sample_operator_config();
        config.publication = ProviderPublicationPolicy {
            enabled: true,
            provider: Some(ProviderKind::Forgejo),
            forgejo: Some(ForgejoPublicationConfig {
                api_base_url: "https://forge.example".to_owned(),
                owner: "acme".to_owned(),
                repository: "project".to_owned(),
                base_branch: "main".to_owned(),
                head_branch: "remora/update".to_owned(),
                token_env: "REMORA_FORGEJO_TOKEN".to_owned(),
                max_response_bytes: 16384,
            }),
            github: None,
            gitlab: None,
        };

        validate_operator_config(&config)
    }

    #[test]
    fn config_accepts_explicit_github_publication() -> Result<()> {
        let mut config = sample_operator_config();
        config.publication = ProviderPublicationPolicy {
            enabled: true,
            provider: Some(ProviderKind::GitHub),
            forgejo: None,
            github: Some(ForgejoPublicationConfig {
                api_base_url: "https://api.github.com".to_owned(),
                owner: "acme".to_owned(),
                repository: "project".to_owned(),
                base_branch: "main".to_owned(),
                head_branch: "remora/update".to_owned(),
                token_env: "REMORA_GITHUB_TOKEN".to_owned(),
                max_response_bytes: 16384,
            }),
            gitlab: None,
        };

        validate_operator_config(&config)
    }

    #[test]
    fn config_accepts_explicit_gitlab_publication() -> Result<()> {
        let mut config = sample_operator_config();
        config.publication = ProviderPublicationPolicy {
            enabled: true,
            provider: Some(ProviderKind::GitLab),
            forgejo: None,
            github: None,
            gitlab: Some(ForgejoPublicationConfig {
                api_base_url: "https://gitlab.example/api/v4".to_owned(),
                owner: "acme".to_owned(),
                repository: "project".to_owned(),
                base_branch: "main".to_owned(),
                head_branch: "remora/update".to_owned(),
                token_env: "REMORA_GITLAB_TOKEN".to_owned(),
                max_response_bytes: 16384,
            }),
        };

        validate_operator_config(&config)
    }

    #[test]
    fn config_rejects_gitlab_publication_with_github_config() -> Result<()> {
        let mut config = sample_operator_config();
        config.publication = ProviderPublicationPolicy {
            enabled: true,
            provider: Some(ProviderKind::GitLab),
            forgejo: None,
            github: Some(ForgejoPublicationConfig {
                api_base_url: "https://api.github.com".to_owned(),
                owner: "acme".to_owned(),
                repository: "project".to_owned(),
                base_branch: "main".to_owned(),
                head_branch: "remora/update".to_owned(),
                token_env: "REMORA_GITHUB_TOKEN".to_owned(),
                max_response_bytes: 16384,
            }),
            gitlab: None,
        };

        assert!(validate_operator_config(&config).is_err());
        Ok(())
    }

    #[test]
    fn config_rejects_plaintext_http_publication_api_base_url() -> Result<()> {
        let mut config = sample_operator_config();
        config.publication = ProviderPublicationPolicy {
            enabled: true,
            provider: Some(ProviderKind::Forgejo),
            forgejo: Some(ForgejoPublicationConfig {
                api_base_url: "http://forge.example".to_owned(),
                owner: "acme".to_owned(),
                repository: "project".to_owned(),
                base_branch: "main".to_owned(),
                head_branch: "remora/update".to_owned(),
                token_env: "REMORA_FORGEJO_TOKEN".to_owned(),
                max_response_bytes: 16384,
            }),
            github: None,
            gitlab: None,
        };

        let error = validate_operator_config(&config).err().ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "test_config",
                reason: "expected plaintext provider API URL to fail".to_owned(),
            }
        })?;
        assert_eq!(
            error,
            remora_core::Error::InvalidPolicy {
                field: "publication.forgejo.api_base_url",
                reason: "API base URL must start with https://".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn config_rejects_plaintext_http_scheduled_provider_api_base_url() -> Result<()> {
        let mut config = sample_schedule_config();
        let repository = config.schedule.repositories.first_mut().ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "test_schedule",
                reason: "missing scheduled repository".to_owned(),
            }
        })?;
        let github =
            repository
                .github
                .as_mut()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test_schedule.github",
                    reason: "missing scheduled GitHub config".to_owned(),
                })?;
        github.api_base_url = "http://api.github.example".to_owned();

        let error = validate_operator_config(&config).err().ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "test_config",
                reason: "expected plaintext scheduled provider API URL to fail".to_owned(),
            }
        })?;
        assert_eq!(
            error,
            remora_core::Error::InvalidPolicy {
                field: "publication.github.api_base_url",
                reason: "API base URL must start with https://".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn config_rejects_ambient_publication_defaults() -> Result<()> {
        let mut config = sample_operator_config();
        config.publication = ProviderPublicationPolicy {
            enabled: false,
            provider: Some(ProviderKind::Forgejo),
            forgejo: None,
            github: None,
            gitlab: None,
        };

        let error = validate_operator_config(&config).err().ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "test_config",
                reason: "expected disabled publication with provider to fail".to_owned(),
            }
        })?;
        assert_eq!(
            error,
            remora_core::Error::InvalidPolicy {
                field: "publication",
                reason: "disabled publication must not include provider configuration".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn config_rejects_enabled_publication_without_provider_config() -> Result<()> {
        let mut config = sample_operator_config();
        config.publication = ProviderPublicationPolicy {
            enabled: true,
            provider: Some(ProviderKind::Gitea),
            forgejo: None,
            github: None,
            gitlab: None,
        };

        let error = validate_operator_config(&config).err().ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "test_config",
                reason: "expected missing forgejo config to fail".to_owned(),
            }
        })?;
        assert_eq!(
            error,
            remora_core::Error::InvalidPolicy {
                field: "publication.forgejo",
                reason: "enabled Forgejo/Gitea publication requires explicit configuration"
                    .to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn apply_dry_run_reports_executable_update_commands() -> Result<()> {
        let root = test_temp_path("remora-cli-apply-executable");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let temp_path = root.join("remora-plan.json");
        let plan = plan_update_run(PlanningInput {
            repository: default_repository(),
            candidates: vec![sample_candidate()],
            policy: default_update_policy(),
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::plain_git(),
            observed_at_unix_ms: 1,
        })?;
        let json = to_json(&plan)?;
        fs::write(&temp_path, json).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let args = string_args(&[
            "apply",
            "--plan",
            &temp_path.display().to_string(),
            "--dry-run",
            "--root",
            &root.display().to_string(),
        ]);
        let output = run_cli(&args)?;
        let _ = fs::remove_dir_all(&root);
        assert!(output.contains("execution_plan"));
        assert!(output.contains("preflight"));
        assert!(output.contains("cargo"));
        assert!(output.contains("--precise"));
        Ok(())
    }

    #[test]
    fn apply_dry_run_reports_isolated_worktree_plan() -> Result<()> {
        let root = test_temp_path("remora-cli-apply-isolated");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let worktree_root = root.with_extension("isolated-worktree");
        let temp_path = root.join("remora-plan.json");
        let plan = plan_update_run(PlanningInput {
            repository: default_repository(),
            candidates: vec![sample_candidate()],
            policy: default_update_policy(),
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::plain_git(),
            observed_at_unix_ms: 1,
        })?;
        fs::write(&temp_path, to_json(&plan)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "apply",
            "--plan",
            &temp_path.display().to_string(),
            "--dry-run",
            "--root",
            &root.display().to_string(),
            "--isolated-worktree",
            &worktree_root.display().to_string(),
            "--base-ref",
            "HEAD",
        ]);
        let output = run_cli(&args)?;
        let _ = fs::remove_dir_all(&root);
        assert!(output.contains("isolation"));
        assert!(output.contains("setup_commands"));
        assert!(output.contains("worktree"));
        assert!(output.contains(&worktree_root.display().to_string()));
        Ok(())
    }

    #[test]
    fn apply_execute_requires_isolated_worktree() -> Result<()> {
        let temp_path = test_temp_path("remora-cli-apply-execute-direct.json");
        let input = remora_core::UpdatePlan {
            repository: default_repository(),
            groups: Vec::new(),
            effects: Vec::new(),
        };
        fs::write(&temp_path, to_json(&input)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "apply",
            "--plan",
            &temp_path.display().to_string(),
            "--execute",
        ]);
        let error = run_cli(&args);
        let _ = fs::remove_file(&temp_path);
        assert!(error.is_err());
        Ok(())
    }

    #[test]
    fn apply_execute_runs_empty_isolated_plan_and_cleans_up() -> Result<()> {
        let root = test_temp_path("remora-cli-apply-execute-isolated");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        initialize_git_repository_with_commit(&root)?;
        let worktree_root = root.with_extension("execute-worktree");
        let _ = fs::remove_dir_all(&worktree_root);
        let temp_path = root.join("remora-plan.json");
        let plan = remora_core::UpdatePlan {
            repository: default_repository(),
            groups: Vec::new(),
            effects: Vec::new(),
        };
        fs::write(&temp_path, to_json(&plan)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        let args = string_args(&[
            "apply",
            "--plan",
            &temp_path.display().to_string(),
            "--execute",
            "--root",
            &root.display().to_string(),
            "--isolated-worktree",
            &worktree_root.display().to_string(),
            "--base-ref",
            "HEAD",
        ]);

        let output = run_cli(&args)?;

        assert!(output.contains("execution_report"));
        assert!(output.contains("workspace_summary"));
        assert!(output.contains("changed_file_count"));
        assert!(output.contains("\"mode\": \"execute\""));
        assert!(output.contains("\"status\": \"Succeeded\""));
        assert!(!worktree_root.exists());
        fs::remove_dir_all(root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        Ok(())
    }

    #[test]
    fn publish_dry_run_validates_execution_report_without_token() -> Result<()> {
        let report_path = write_temp_json(
            "remora-cli-publish-report.json",
            &successful_apply_report(),
        )?;
        let config_path = write_temp_json(
            "remora-cli-publish-config.json",
            &sample_enabled_publication_config(),
        )?;
        let args = string_args(&[
            "publish",
            "--execution-report",
            &report_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
        ]);

        let output = run_cli(&args)?;

        let _ = fs::remove_file(report_path);
        let _ = fs::remove_file(config_path);
        assert!(output.contains("\"command\": \"publish\""));
        assert!(output.contains("\"mode\": \"dry-run\""));
        assert!(output.contains("dry-run://remora/change-requests/remora/update"));
        assert!(output.contains("refs/heads/remora/update"));
        assert!(output.contains("\"status\": \"Published\""));
        Ok(())
    }

    #[test]
    fn publish_dry_run_rejects_missing_pushed_ref_before_token() -> Result<()> {
        let mut report = successful_apply_report();
        let execution_report = report.execution_report.as_mut().ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected execution report".to_owned(),
            }
        })?;
        let commit = execution_report.prepared_commit.as_mut().ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected prepared commit".to_owned(),
            }
        })?;
        commit.pushed_ref = None;
        for draft in &mut execution_report.change_request_drafts {
            draft.pushed_ref = None;
        }
        let report_path = write_temp_json("remora-cli-publish-unpushed-report.json", &report)?;
        let config_path = write_temp_json(
            "remora-cli-publish-unpushed-config.json",
            &sample_enabled_publication_config(),
        )?;
        let args = string_args(&[
            "publish",
            "--execution-report",
            &report_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
        ]);

        let error = run_cli(&args)
            .err()
            .ok_or_else(|| remora_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected missing pushed-ref evidence to fail".to_owned(),
            })?;

        let _ = fs::remove_file(report_path);
        let _ = fs::remove_file(config_path);
        assert_eq!(
            error,
            remora_core::Error::InvalidPolicy {
                field: "publication.pushed_ref",
                reason: "Forgejo/Gitea publication requires pushed-ref evidence from apply --push-remote"
                    .to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn publish_dry_run_rejects_mismatched_configured_head_branch() -> Result<()> {
        let report_path = write_temp_json(
            "remora-cli-publish-head-mismatch-report.json",
            &successful_apply_report(),
        )?;
        let mut config = sample_enabled_publication_config();
        config
            .publication
            .forgejo
            .as_mut()
            .ok_or_else(|| remora_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected forgejo config".to_owned(),
            })?
            .head_branch = "remora/other".to_owned();
        let config_path =
            write_temp_json("remora-cli-publish-head-mismatch-config.json", &config)?;
        let args = string_args(&[
            "publish",
            "--execution-report",
            &report_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
        ]);

        let error = run_cli(&args)
            .err()
            .ok_or_else(|| remora_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected mismatched head branch to fail".to_owned(),
            })?;

        let _ = fs::remove_file(report_path);
        let _ = fs::remove_file(config_path);
        assert_eq!(
            error,
            remora_core::Error::InvalidPolicy {
                field: "publication.forgejo.head_branch",
                reason: "configured head branch must match prepared pushed branch".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn publish_rejects_disabled_publication() -> Result<()> {
        let report_path = write_temp_json(
            "remora-cli-publish-disabled-report.json",
            &successful_apply_report(),
        )?;
        let config_path = write_temp_json(
            "remora-cli-publish-disabled-config.json",
            &sample_operator_config(),
        )?;
        let args = string_args(&[
            "publish",
            "--execution-report",
            &report_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
        ]);

        let error = run_cli(&args)
            .err()
            .ok_or_else(|| remora_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected disabled publication to fail".to_owned(),
            })?;

        let _ = fs::remove_file(report_path);
        let _ = fs::remove_file(config_path);
        assert_eq!(
            error,
            remora_core::Error::InvalidPolicy {
                field: "publication.enabled",
                reason: "publication must be enabled explicitly".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn publish_requires_apply_execute_report() -> Result<()> {
        let mut report = successful_apply_report();
        report.execution_report = None;
        let report_path = write_temp_json("remora-cli-publish-missing-report.json", &report)?;
        let config_path = write_temp_json(
            "remora-cli-publish-missing-config.json",
            &sample_enabled_publication_config(),
        )?;
        let args = string_args(&[
            "publish",
            "--execution-report",
            &report_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--dry-run",
        ]);

        let error = run_cli(&args)
            .err()
            .ok_or_else(|| remora_core::Error::InvalidPolicy {
                field: "test_publish",
                reason: "expected missing execution report to fail".to_owned(),
            })?;

        let _ = fs::remove_file(report_path);
        let _ = fs::remove_file(config_path);
        assert_eq!(
            error,
            remora_core::Error::InvalidPolicy {
                field: "publish.execution_report",
                reason: "publish requires an apply --execute report with execution_report evidence"
                    .to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn report_summarizes_plan() -> Result<()> {
        let temp_path = test_temp_path("remora-cli-report-plan.json");
        let plan = plan_update_run(PlanningInput {
            repository: default_repository(),
            candidates: vec![sample_candidate()],
            policy: default_update_policy(),
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::plain_git(),
            observed_at_unix_ms: 1,
        })?;
        let json = to_json(&plan)?;
        fs::write(&temp_path, json).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_file",
            reason: error.to_string(),
        })?;
        let args = string_args(&["report", "--plan", &temp_path.display().to_string()]);
        let output = run_cli(&args)?;
        let _ = fs::remove_file(&temp_path);
        assert!(output.contains("repository=local/repository"));
        assert!(output.contains("groups=1"));
        Ok(())
    }

    #[test]
    fn external_analysis_wrap_vericoder_writes_valid_artifact() -> Result<()> {
        let root = test_temp_path("remora-cli-wrap-vericoder");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let trajectory_path = root.join("record.json");
        let output_path = root.join("wrapped").join("external-analysis.json");
        let report_path = root.join("reports").join("wrap-report.json");
        fs::write(&trajectory_path, vericoder_trajectory_fixture()).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;

        let args = string_args(&[
            "external-analysis",
            "wrap-vericoder",
            "--trajectory",
            &trajectory_path.display().to_string(),
            "--trajectory-digest",
            "sha256:15f514ed226a95d21189b207c431e54e6bccf41de6ee9ee175d056df57903102",
            "--repository-id",
            "repo-a",
            "--selected-text-digest",
            "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "--output",
            &output_path.display().to_string(),
            "--report",
            &report_path.display().to_string(),
        ]);
        let report = run_cli(&args)?;

        assert!(report.contains("external-analysis wrap-vericoder"));
        assert!(report.contains("\"status\": \"ok\""));
        assert!(output_path.exists());
        assert!(report_path.exists());
        let persisted_report: VericoderTrajectoryWrapperReport = read_json_file(&report_path)?;
        assert_eq!(persisted_report.status, "ok");
        assert_eq!(persisted_report.observation_count, 1);
        let artifact: remora_core::ExternalAnalysisArtifact = read_json_file(&output_path)?;
        artifact.validate(ExternalAnalysisBounds::conservative_default())?;
        assert_eq!(
            artifact.provenance.tool_kind,
            remora_core::ExternalAnalysisToolKind::VericoderMvp
        );
        assert_eq!(artifact.observations.len(), 1);
        let observation =
            artifact
                .observations
                .first()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test_observation",
                    reason: "missing observation".to_owned(),
                })?;
        assert_eq!(observation.reason_code, "vericoder-proof-verified");
        let span =
            observation
                .span
                .as_ref()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test_span",
                    reason: "missing span".to_owned(),
                })?;
        assert_eq!(span.repository_id, "repo-a");
        assert_eq!(
            span.file_path,
            "verified-logic/seeds/bounds-index-placeholder/src/input.rs"
        );
        assert_eq!(span.start_line, 4);
        assert_eq!(span.end_line, 10);
        assert_eq!(
            span.selected_text_digest,
            "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        );
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn external_analysis_wrap_vericoder_rejects_wrong_schema() -> Result<()> {
        let root = test_temp_path("remora-cli-wrap-vericoder-bad-schema");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_dir",
            reason: error.to_string(),
        })?;
        let trajectory_path = root.join("record.json");
        let output_path = root.join("external-analysis.json");
        let mut value: serde_json::Value = serde_json::from_str(vericoder_trajectory_fixture())
            .map_err(|error| remora_core::Error::InvalidPolicy {
                field: "test_json",
                reason: error.to_string(),
            })?;
        value
            .as_object_mut()
            .ok_or_else(|| remora_core::Error::InvalidPolicy {
                field: "test_json",
                reason: "fixture must be an object".to_owned(),
            })?
            .insert(
                "schema_version".to_owned(),
                serde_json::json!("vericoder.future.v9"),
            );
        fs::write(&trajectory_path, to_json(&value)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;

        let args = string_args(&[
            "external-analysis",
            "wrap-vericoder",
            "--trajectory",
            &trajectory_path.display().to_string(),
            "--trajectory-digest",
            "sha256:15f514ed226a95d21189b207c431e54e6bccf41de6ee9ee175d056df57903102",
            "--repository-id",
            "repo-a",
            "--output",
            &output_path.display().to_string(),
        ]);
        let result = run_cli(&args);
        let _ = fs::remove_dir_all(&root);
        assert!(matches!(
            result,
            Err(remora_core::Error::InvalidPolicy {
                field: "external_analysis.wrap_vericoder.schema_version",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn reasoning_profile_catalog_can_supply_qwen_fallback_config() -> Result<()> {
        let mut config = sample_schedule_config();
        let qwen_profile = ReasoningOperatorPolicy {
            profile: None,
            cli: "clankers".to_owned(),
            binary: "../clankers/target/debug/clankers".to_owned(),
            model: Some("user.Qwen3.6-35B-A3B".to_owned()),
            provider: None,
            toolsets: Some("none".to_owned()),
            timeout_secs: Some(600),
            max_stdout_bytes: Some(65_536),
            max_stderr_bytes: Some(16_384),
            env_vars: vec![ReasoningEnvVarPolicy {
                name: "OLLAMA_HOST".to_owned(),
                value: "http://192.0.2.10:13305".to_owned(),
            }],
            isolated_home: true,
            fallbacks: Vec::new(),
        };
        config
            .reasoning_profiles
            .insert("qwen36_local".to_owned(), qwen_profile);
        config.reasoning.fallbacks = vec!["qwen36_local".to_owned()];

        validate_operator_config(&config)?;
        let reasoning = reasoning_cli_config_from_policy(
            config.bounds,
            &config.reasoning_profiles,
            &config.reasoning,
        )?;
        assert_eq!(reasoning.fallback_configs.len(), 1);
        let fallback = reasoning.fallback_configs.first().ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "test.reasoning.fallback_configs",
                reason: "missing fallback config".to_owned(),
            }
        })?;
        assert_eq!(fallback.model.as_deref(), Some("user.Qwen3.6-35B-A3B"));
        assert_eq!(fallback.toolsets.as_deref(), Some("none"));
        assert!(fallback.isolated_home);
        assert_eq!(fallback.env_vars.len(), 1);
        let env_var = fallback.env_vars.first().ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "test.reasoning.env_vars",
                reason: "missing fallback env var".to_owned(),
            }
        })?;
        assert_eq!(env_var.name, "OLLAMA_HOST");
        Ok(())
    }

    #[test]
    fn scheduled_repository_can_select_reasoning_profile_as_primary() -> Result<()> {
        let mut config = sample_schedule_config();
        let mut qwen_profile = default_reasoning_policy();
        qwen_profile.model = Some("user.Qwen3.6-35B-A3B".to_owned());
        qwen_profile.provider = None;
        qwen_profile.toolsets = Some("none".to_owned());
        qwen_profile.env_vars = vec![ReasoningEnvVarPolicy {
            name: "OLLAMA_HOST".to_owned(),
            value: "http://192.0.2.10:13305".to_owned(),
        }];
        qwen_profile.isolated_home = true;
        config
            .reasoning_profiles
            .insert("qwen_primary".to_owned(), qwen_profile);
        let repository = config.schedule.repositories.first_mut().ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "test.schedule.repositories",
                reason: "missing scheduled repository".to_owned(),
            }
        })?;
        repository.reasoning_profile = Some("qwen_primary".to_owned());

        validate_operator_config(&config)?;
        let repository = config.schedule.repositories.first().ok_or_else(|| {
            remora_core::Error::InvalidPolicy {
                field: "test.schedule.repositories",
                reason: "missing scheduled repository".to_owned(),
            }
        })?;
        let selected = selected_repository_reasoning_policy(&config, repository)?;
        assert_eq!(selected.model.as_deref(), Some("user.Qwen3.6-35B-A3B"));
        assert_eq!(selected.toolsets.as_deref(), Some("none"));
        assert!(selected.isolated_home);
        Ok(())
    }


    fn vericoder_trajectory_fixture() -> &'static str {
        r#"{
  "id": "bounds-index-placeholder-trajectory-001",
  "schema_version": "vericoder.trajectory-record.v1",
  "status": "Accepted",
  "original_candidate": {
    "id": "bounds-index-placeholder",
    "node_kind": "Function",
    "source": {
      "path": "verified-logic/seeds/bounds-index-placeholder/src/input.rs",
      "sha256": "bd4b11119a52da4cac74c9c7babe4d9ec9783e09b27cf9fa1093100f62092929"
    },
    "span": {
      "line_start": 4,
      "line_end": 10
    }
  },
  "oracle_outcome": {
    "exit_status": 0,
    "kind": "Verified",
    "promote_to_trajectory_archive": true,
    "sha256": "c3f90c280fb8bf8534be401bf3cf81e33acd08420a4d06f9df1e80961e613faf",
    "transcript": "verified-logic/seeds/bounds-index-placeholder/transcripts/verus.txt"
  },
  "final_contract": {
    "family": "Bounds"
  },
  "index": {
    "local_record_path": "verified-logic/trajectories/bounds-index-placeholder/record.json",
    "proof_family": "Bounds"
  }

}"#
    }

    fn initialize_git_repository_with_commit(root: &Path) -> Result<()> {
        run_git(root, &["init", "-q"])?;
        fs::write(root.join("README.md"), "fixture\n").map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        run_git(root, &["add", "README.md"])?;
        run_git(
            root,
            &[
                "-c",
                "user.name=Remora Test",
                "-c",
                "user.email=remora@example.invalid",
                "commit",
                "-q",
                "-m",
                "initial fixture",
            ],
        )
    }

    fn run_git(root: &Path, args: &[&str]) -> Result<()> {
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .map_err(|error| remora_core::Error::InvalidPolicy {
                field: "test_git",
                reason: error.to_string(),
            })?;
        if output.status.success() {
            return Ok(());
        }
        invalid_policy(
            "test_git",
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        )
    }
