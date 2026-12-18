    use super::*;
    use remora_core::{
        ChangeRequestRef, DependencyName, DiffFileObservation, DiffObservation, Ecosystem,
        ForgeProviderDescriptor, GitTransportKind, LineRange, ProviderNativeObjectKind,
        ProviderObjectIdMappingEvidence, ReviewFinding, ReviewFindingSource, ReviewInlineAnchor,
        ReviewInlineSide, ReviewPolicy, ReviewSeverity, RiskLevel, UpdateKind, VersionText,
    };
    use remora_std::{
        CommandExecutionPhase, CommandExecutionResult, CommandExecutionRunStatus,
        CommandExecutionStatus, ExecutableCommand, PhasedCommandExecutionResult,
        PreflightCheckStatus, PreflightStatus, PreparedChangeRequestDraft, PreparedGitCommit,
        PreparedGitPush, WorkspaceMutationSummary, WorkspacePreflightCheck,
        WorkspacePreflightReport,
    };

    static TEMP_PATH_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    fn string_args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    fn test_temp_path(name: &str) -> PathBuf {
        let counter = TEMP_PATH_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "remora-test-{}-{nanos}-{counter}-{name}",
            std::process::id()
        ))
    }

    fn sample_operator_config() -> OperatorConfig {
        OperatorConfig {
            contract_authority: Some(nickel_only_contract_authority(
                "external operator/dashboard-facing contracts are declared in Nickel",
            )),
            bounds: RunBounds::conservative_default(),
            update_policy: default_update_policy(),
            forge_capabilities: ForgeCapabilities::plain_git(),
            publication: ProviderPublicationPolicy {
                enabled: false,
                provider: None,
                forgejo: None,
                github: None,
                gitlab: None,
            },
            reasoning: default_reasoning_policy(),
            reasoning_profiles: BTreeMap::new(),
            review: ReviewOperatorPolicy {
                tone: "concise, evidence-backed, forge-neutral".to_owned(),
                min_confidence_to_comment: 80,
                escalate_on_low_confidence: true,
            },
            grouping: GroupingPolicy {
                separate_security_updates: true,
                max_updates_per_change_request: 4,
            },
            schedule: ReviewSchedulePolicy::default(),
        }
    }

    fn sample_candidate() -> UpdateCandidate {
        UpdateCandidate {
            dependency: DependencyName {
                value: "serde".to_owned(),
            },
            ecosystem: Ecosystem::Cargo,
            manifest_path: "Cargo.toml".to_owned(),
            current_version: VersionText {
                value: "1.0.0".to_owned(),
            },
            target_version: VersionText {
                value: "1.0.1".to_owned(),
            },
            update_kind: UpdateKind::Patch,
            risk: RiskLevel::Low,
        }
    }

    fn sample_major_candidate() -> UpdateCandidate {
        let mut candidate = sample_candidate();
        candidate.target_version = VersionText {
            value: "2.0.0".to_owned(),
        };
        candidate.update_kind = UpdateKind::Major;
        candidate.risk = RiskLevel::High;
        candidate
    }

    fn sample_plan_input_file() -> PlanInputFile {
        PlanInputFile {
            repository: default_repository(),
            candidates: vec![sample_candidate()],
            policy: None,
            forge_capabilities: None,
            observed_at_unix_ms: 1,
        }
    }

    fn sample_operator_stint(
        dirty_state: DirtyState,
        budget_decision: BudgetDecision,
    ) -> OperatorStint {
        let verification_receipt = SideEffectReceipt {
            id: "verify-core".to_owned(),
            kind: SideEffectKind::Verification,
            status: ReceiptStatus::Success,
            evidence: vec![remora_core::ReceiptEvidence::CommandStatus {
                command_summary: "cargo test -p remora-core".to_owned(),
                exit_code: 0,
            }],
            artifacts: Vec::new(),
            reason_code: None,
        };
        let commit_receipt = SideEffectReceipt {
            id: "commit".to_owned(),
            kind: SideEffectKind::GitCommit,
            status: ReceiptStatus::Success,
            evidence: vec![remora_core::ReceiptEvidence::CommitHash {
                hash: "abc123".to_owned(),
            }],
            artifacts: Vec::new(),
            reason_code: None,
        };
        OperatorStint {
            id: "stint-test".to_owned(),
            objective: "persist operator stint artifacts".to_owned(),
            workflow: remora_core::WorkflowKind::CodeReview,
            repository: remora_core::RepoResumePacket {
                repository: default_repository(),
                branch: "main".to_owned(),
                head_ref: Some("abc123".to_owned()),
                dirty_state,
                active_openspec_changes: vec![remora_core::OpenSpecChangeSummary {
                    name: "add-operator-stint-operability".to_owned(),
                    done_tasks: 4,
                    todo_tasks: 6,
                    in_progress_tasks: 0,
                }],
                latest_dashboard_artifacts: Vec::new(),
            },
            budget: remora_core::BudgetState {
                tool_calls_used: 4,
                max_tool_calls: 64,
                context_bytes_used: 1024,
                max_context_bytes: 65_536,
                decision: budget_decision,
                reason_code: None,
            },
            receipts: vec![verification_receipt.clone(), commit_receipt],
            delegation_receipts: Vec::new(),
            verified_commit: Some(VerifiedCommitReceipt {
                status: ReceiptStatus::Success,
                commit_hash: Some("abc123".to_owned()),
                pushed_remote: None,
                pushed_ref: None,
                verification_receipts: vec![verification_receipt],
            }),
            post_run_review: Some(PostRunReviewSummary {
                outcome: StintOutcome::Completed,
                changed_summary: "wrote operator artifacts".to_owned(),
                verification_summary: "tests passed".to_owned(),
                dirty_state,
                commit_status: ReceiptStatus::Success,
                push_status: ReceiptStatus::Pending,
                next_step: "continue artifact status integration because receipts are persisted"
                    .to_owned(),
                reason_code: None,
                policy_suggestions: Vec::new(),
            }),
        }
    }

    fn sample_reasoning_request() -> HermesRequest {
        HermesRequest {
            purpose: remora_core::HermesPurpose::AssessUpdateRisk,
            prompt: "assess serde update risk".to_owned(),
            context: "serde 1.0.0 to 2.0.0".to_owned(),
            response_schema: "RiskAssessment".to_owned(),
            max_context_bytes: 1024,
            max_attempts: 1,
        }
    }

    fn sample_review_input() -> CodeReviewInput {
        CodeReviewInput {
            repository: default_repository(),
            change_request: ChangeRequestRef {
                id: "cr-7".to_owned(),
                title: "tighten review path".to_owned(),
                source_branch: "feature/review".to_owned(),
                target_branch: "main".to_owned(),
            },
            diff: DiffObservation {
                files: vec![DiffFileObservation {
                    path: "src/lib.rs".to_owned(),
                    hunks: 2,
                    added_lines: 8,
                    deleted_lines: 1,
                    bytes: 512,
                    inline_anchors: vec![ReviewInlineAnchor {
                        commit_id: "abc123".to_owned(),
                        file_path: "src/lib.rs".to_owned(),
                        line: 3,
                        side: ReviewInlineSide::Right,
                        start_line: None,
                        start_side: None,
                    }],
                }],
                total_hunks: 2,
                total_added_lines: 8,
                total_deleted_lines: 1,
                total_bytes: 512,
            },
            deterministic_findings: vec![ReviewFinding {
                source: ReviewFindingSource::Deterministic,
                severity: ReviewSeverity::Warning,
                category: "bounds".to_owned(),
                message: "Preserve explicit output bounds.".to_owned(),
                file_path: Some("src/lib.rs".to_owned()),
                line_range: Some(LineRange { start: 3, end: 3 }),
                confidence: 95,
                suggested_remediation: Some("Keep the cap close to the write.".to_owned()),
            }],
            ci_failures: Vec::new(),
            policy: ReviewPolicy {
                publish_inline_comments: true,
                allow_summary_fallback: true,
                request_hermes_for_complex_diff: true,
                min_comment_confidence: 80,
                max_repair_attempts: 1,
            },
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::full_review_forge(),
            observed_at_unix_ms: 1,
        }
    }

    fn sample_forgejo_review_input() -> CodeReviewInput {
        let mut input = sample_review_input();
        input.repository = RepositoryRef {
            forge: ForgeKind::Forgejo,
            owner: "acme".to_owned(),
            name: "project".to_owned(),
            default_branch: BranchName {
                value: "main".to_owned(),
            },
        };
        input.change_request.id = "7".to_owned();
        input
    }

    #[test]
    fn inline_anchor_coverage_report_counts_anchors_by_side() -> Result<()> {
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
        file.inline_anchors.push(ReviewInlineAnchor {
            commit_id: "abc123".to_owned(),
            file_path: "src/lib.rs".to_owned(),
            line: 2,
            side: ReviewInlineSide::Left,
            start_line: None,
            start_side: None,
        });

        let report = inline_anchor_coverage_report("test", &input)?;
        let file_report =
            report
                .files
                .first()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.coverage.files",
                    reason: "missing coverage file".to_owned(),
                })?;
        assert_eq!(report.total_anchor_count, 2);
        assert_eq!(report.left_anchor_count, 1);
        assert_eq!(report.right_anchor_count, 1);
        assert_eq!(report.files_with_anchors, 1);
        assert_eq!(file_report.left_anchor_count, 1);
        assert_eq!(file_report.right_anchor_count, 1);
        Ok(())
    }

    #[test]
    fn plain_git_publication_fails_closed_with_local_artifact_guidance() -> Result<()> {
        let mut config = sample_operator_config();
        config.publication = ProviderPublicationPolicy {
            enabled: true,
            provider: Some(ProviderKind::PlainGit),
            forgejo: None,
            github: None,
            gitlab: None,
        };

        let error = validate_operator_config(&config)
            .err()
            .ok_or_else(|| remora_core::Error::InvalidPolicy {
                field: "test.plain_git_publication",
                reason: "expected plain Git publication to fail closed".to_owned(),
            })?;

        assert!(error.to_string().contains("missing-forge-capability"));
        assert!(error.to_string().contains("manual review"));
        Ok(())
    }

    #[test]
    fn disabled_plain_git_config_validates_for_manual_patch_series_runs() -> Result<()> {
        let config = sample_operator_config();

        validate_operator_config(&config)?;
        assert_eq!(config.update_policy.publication_mode, PublicationMode::PatchSeries);
        assert_eq!(config.forge_capabilities, ForgeCapabilities::plain_git());
        assert!(!config.publication.enabled);
        Ok(())
    }

    fn sample_enabled_publication_config() -> OperatorConfig {
        let mut config = sample_operator_config();
        config.forge_capabilities = ForgeCapabilities::full_review_forge();
        config.update_policy.publication_mode = PublicationMode::DraftChangeRequest;
        config.publication = ProviderPublicationPolicy {
            enabled: true,
            provider: Some(ProviderKind::Forgejo),
            forgejo: Some(ForgejoPublicationConfig {
                api_base_url: "https://forge.example".to_owned(),
                owner: "acme".to_owned(),
                repository: "project".to_owned(),
                base_branch: "main".to_owned(),
                head_branch: "remora/update".to_owned(),
                token_env: "REMORA_FORGEJO_TOKEN_NOT_SET".to_owned(),
                max_response_bytes: 16384,
            }),
            github: None,
            gitlab: None,
        };
        config
    }

    fn disposable_publication_config() -> OperatorConfig {
        let mut config = sample_enabled_publication_config();
        config.publication.forgejo = Some(ForgejoPublicationConfig {
            api_base_url: "https://forge.example".to_owned(),
            owner: "remora-dogfood".to_owned(),
            repository: "remora-disposable-fixture".to_owned(),
            base_branch: "main".to_owned(),
            head_branch: "remora/update".to_owned(),
            token_env: "REMORA_FORGEJO_TOKEN_NOT_SET".to_owned(),
            max_response_bytes: 16384,
        });
        config
    }

    fn disposable_lane_config(mode: DisposableForgeLaneMode) -> DisposableForgeLaneConfig {
        DisposableForgeLaneConfig {
            mode,
            provider: ForgeKind::Forgejo,
            api_base_url: "https://forge.example".to_owned(),
            owner: "remora-dogfood".to_owned(),
            repository: "remora-disposable-fixture".to_owned(),
            base_branch: "main".to_owned(),
            head_branch: "remora/update".to_owned(),
            allowed_api_base_urls: vec!["https://forge.example".to_owned()],
            disposable_markers: vec!["disposable".to_owned(), "dogfood".to_owned()],
        }
    }

    fn successful_apply_report() -> ApplyReport {
        ApplyReport {
            command: "apply".to_owned(),
            mode: "execute".to_owned(),
            effect_count: 1,
            effects: Vec::new(),
            execution_plan: CommandExecutionPlan {
                preflight: WorkspacePreflightReport {
                    status: PreflightStatus::Ready,
                    root: "/tmp/remora-test".to_owned(),
                    command_count: 1,
                    mutating_command_count: 1,
                    checks: vec![WorkspacePreflightCheck {
                        name: "git_available".to_owned(),
                        status: PreflightCheckStatus::Pass,
                        detail: "git found".to_owned(),
                    }],
                },
                setup_commands: Vec::new(),
                effects: Vec::new(),
                cleanup_commands: Vec::new(),
                isolation: None,
                git_push: None,
            },
            execution_report: Some(CommandExecutionReport {
                status: CommandExecutionRunStatus::Succeeded,
                preflight: WorkspacePreflightReport {
                    status: PreflightStatus::Ready,
                    root: "/tmp/remora-test".to_owned(),
                    command_count: 1,
                    mutating_command_count: 1,
                    checks: vec![WorkspacePreflightCheck {
                        name: "git_available".to_owned(),
                        status: PreflightCheckStatus::Pass,
                        detail: "git found".to_owned(),
                    }],
                },
                results: vec![PhasedCommandExecutionResult {
                    phase: CommandExecutionPhase::Effect,
                    effect_index: Some(1),
                    result: CommandExecutionResult {
                        command: ExecutableCommand {
                            program: "cargo".to_owned(),
                            args: vec!["check".to_owned()],
                            working_directory: "/tmp/remora-test".to_owned(),
                            description: "run checks on `remora/update`".to_owned(),
                            mutates_workspace: false,
                        },
                        status: CommandExecutionStatus::Succeeded,
                        exit_code: Some(0),
                        stdout_bytes: 0,
                        stderr_bytes: 0,
                        stdout: String::new(),
                        stderr: String::new(),
                    },
                }],
                workspace_summary: Some(WorkspaceMutationSummary {
                    root: "/tmp/remora-test".to_owned(),
                    changed_file_count: 1,
                    changed_files: vec!["Cargo.lock".to_owned()],
                    diff_stat: "Cargo.lock | 2 +-".to_owned(),
                    diff_stat_bytes: 18,
                }),
                prepared_commit: Some(PreparedGitCommit {
                    branch_name: "remora/update".to_owned(),
                    commit_id: "abc123".to_owned(),
                    subject: "Update serde".to_owned(),
                    committed_file_count: 1,
                    pushed_ref: Some(PreparedGitPush {
                        remote: "origin".to_owned(),
                        ref_name: "refs/heads/remora/update".to_owned(),
                        commit_id: "abc123".to_owned(),
                        stdout_bytes: 0,
                        stderr_bytes: 0,
                    }),
                }),
                change_request_drafts: vec![PreparedChangeRequestDraft {
                    effect_index: 2,
                    title: "Update serde".to_owned(),
                    body: "Prepared by guarded execution.".to_owned(),
                    branch_name: "remora/update".to_owned(),
                    mode: PublicationMode::DraftChangeRequest,
                    changed_file_count: 1,
                    changed_files: vec!["Cargo.lock".to_owned()],
                    diff_stat: "Cargo.lock | 2 +-".to_owned(),
                    diff_stat_bytes: 18,
                    commit_id: Some("abc123".to_owned()),
                    prepared_branch_name: Some("remora/update".to_owned()),
                    pushed_ref: Some("refs/heads/remora/update".to_owned()),
                }],
            }),
        }
    }

    fn write_temp_json<T: Serialize>(name: &str, value: &T) -> Result<PathBuf> {
        let path = test_temp_path(name);
        fs::write(&path, to_json(value)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_file",
                reason: error.to_string(),
            }
        })?;
        Ok(path)
    }

    fn write_temp_script(name: &str, content: &str) -> Result<PathBuf> {
        let path = test_temp_path(name);
        let content = match content.strip_prefix("#!/usr/bin/env ") {
            Some(rest) => {
                let env_path = std::env::var_os("PATH")
                    .and_then(|path| {
                        std::env::split_paths(&path)
                            .map(|entry| entry.join("env"))
                            .find(|candidate| candidate.is_file())
                    })
                    .ok_or_else(|| remora_core::Error::InvalidPolicy {
                        field: "test_script_env",
                        reason: "unable to resolve env from PATH for executable test fixture".to_owned(),
                    })?;
                format!("#!{} {}", env_path.display(), rest)
            }
            None => content.to_owned(),
        };
        fs::write(&path, content).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test_script",
            reason: error.to_string(),
        })?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut permissions = fs::metadata(&path)
                .map_err(|error| remora_core::Error::InvalidPolicy {
                    field: "test_script_metadata",
                    reason: error.to_string(),
                })?
                .permissions();
            permissions.set_mode(0o700);
            fs::set_permissions(&path, permissions).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test_script_chmod",
                    reason: error.to_string(),
                }
            })?;
        }
        Ok(path)
    }

    fn sample_aspen_mapping(
        repository_id: &str,
        source_object_id: &str,
        target_object_id: &str,
    ) -> ProviderObjectIdMappingEvidence {
        ProviderObjectIdMappingEvidence {
            repository_id: repository_id.to_owned(),
            source_kind: ProviderNativeObjectKind::GitSha1,
            source_object_id: source_object_id.to_owned(),
            target_kind: ProviderNativeObjectKind::AspenBlake3,
            target_object_id: target_object_id.to_owned(),
            provenance: "test bridge mapping".to_owned(),
        }
    }

    fn sample_aspen_patch_dry_run_input() -> AspenPatchDryRunInput {
        AspenPatchDryRunInput {
            repository: RepositoryRef {
                forge: ForgeKind::Aspen,
                owner: "aspen-owner".to_owned(),
                name: "aspen-repo".to_owned(),
                default_branch: BranchName {
                    value: "main".to_owned(),
                },
            },
            draft: ChangeRequestDraft {
                title: "Update serde".to_owned(),
                body: "Prepared by Remora.".to_owned(),
                branch_name: "remora/update".to_owned(),
                mode: PublicationMode::DraftChangeRequest,
            },
            config: AspenAdapterConfig {
                repository_id: "aspen-repo-1".to_owned(),
                provider_endpoint: "fixture://aspen".to_owned(),
                base_git_sha1: "1111111111111111111111111111111111111111".to_owned(),
                head_git_sha1: "2222222222222222222222222222222222222222".to_owned(),
                base_mapping: sample_aspen_mapping(
                    "aspen-repo-1",
                    "1111111111111111111111111111111111111111",
                    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                ),
                head_mapping: sample_aspen_mapping(
                    "aspen-repo-1",
                    "2222222222222222222222222222222222222222",
                    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                ),
                max_patch_handle_bytes: 512,
                max_diagnostic_bytes: 512,
            },
        }
    }

    #[test]
    fn review_product_sample_points_to_report_command() -> Result<()> {
        let output = run_cli(&string_args(&["review-product-sample"]))?;
        let surfaces: Vec<ProductSurfaceDescriptor> = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "review_product_sample.output",
                reason: error.to_string(),
            }
        })?;
        assert!(surfaces.iter().any(|surface| surface.entrypoint
            == "remora review-product-report --state-dir <dir> [--review-state-dir <dir>]"));
        assert!(surfaces.iter().all(|surface| surface.forge_neutral));
        Ok(())
    }

    #[test]
    fn review_product_template_reports_nickel_manifest_contract() -> Result<()> {
        let output = run_cli(&string_args(&["review-product-template"]))?;
        let report: ReviewProductTemplateReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "review_product_template.output",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.command, "review-product-template");
        assert_eq!(report.status, "available");
        assert_eq!(report.schema_version, "remora.review-product-template.v1");
        assert_eq!(report.template_id, "remora-default-review-product-template");
        assert_eq!(report.template_path, "config/remora/review-product-template.ncl");
        assert_eq!(report.artifact_count, 8);
        assert_eq!(report.manifest_field, "manifest");
        assert_eq!(
            report.nickel_export_command,
            "nickel export config/remora/review-product-template.ncl --field manifest"
        );
        Ok(())
    }

    #[test]
    fn review_product_template_rejects_arguments() -> Result<()> {
        let error = run_cli(&string_args(&["review-product-template", "--state-dir", "tmp"]));
        assert!(matches!(
            error,
            Err(remora_core::Error::InvalidPolicy { field, .. }) if field == "argument"
        ));
        Ok(())
    }

    #[test]
    fn dashboard_contracts_reports_nickel_manifest_contract() -> Result<()> {
        let output = run_cli(&string_args(&["dashboard", "contracts"]))?;
        let report: DashboardContractsReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "dashboard_contracts.output",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.command, "dashboard contracts");
        assert_eq!(report.status, "available");
        assert_eq!(report.schema_version, "remora.dashboard-contracts.v1");
        assert_eq!(report.contract_set_id, "remora-default-dashboard-contracts");
        assert_eq!(report.manifest_path, "config/remora/dashboard-contracts.ncl");
        assert_eq!(report.manifest_field, "manifest");
        assert_eq!(report.dashboard_contract_count, 9);
        assert_eq!(report.dashboard_contracts.len(), 9);
        assert_eq!(report.contract_authority.owner, "nickel");
        assert_eq!(report.contract_authority.mode, "nickel-only");
        assert_eq!(
            report.contract_authority.prohibited_parallel_formats,
            vec!["json-schema".to_owned()]
        );
        assert_eq!(
            report.nickel_export_command,
            "nickel export config/remora/dashboard-contracts.ncl --field manifest"
        );
        assert!(report
            .dashboard_contracts
            .iter()
            .any(|entry| entry.role == "radar_correlation_dashboard"));
        Ok(())
    }

    #[test]
    fn dashboard_contracts_rejects_arguments() -> Result<()> {
        let error = run_cli(&string_args(&["dashboard", "contracts", "--format", "json"]));
        assert!(matches!(
            error,
            Err(remora_core::Error::InvalidPolicy { field, .. }) if field == "argument"
        ));
        Ok(())
    }

    #[test]
    fn review_product_report_writes_bounded_artifacts() -> Result<()> {
        let state_dir = test_temp_path("review-product-report");
        let output = run_cli(&string_args(&[
            "review-product-report",
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let report: ReviewProductReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "review_product_report.output",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.command, "review-product-report");
        assert_eq!(report.status, "written");
        assert_eq!(report.input_source, "sample");
        assert_eq!(report.artifact_count, 7);
        assert_eq!(report.surface_count, 2);

        let artifact_paths = [
            &report.paths.product_surfaces_path,
            &report.paths.knowledge_base_path,
            &report.paths.walkthrough_path,
            &report.paths.reviewer_lifecycle_path,
            &report.paths.finishing_touches_path,
            &report.paths.analyzer_catalog_path,
            &report.paths.issue_workflow_path,
        ];
        for artifact_path in artifact_paths {
            let content = fs::read_to_string(artifact_path).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "review_product_report.artifact_path",
                    reason: error.to_string(),
                }
            })?;
            let _: serde_json::Value = serde_json::from_str(&content).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "review_product_report.artifact_json",
                    reason: error.to_string(),
                }
            })?;
        }
        assert!(state_dir.join("review-product-report.json").exists());
        Ok(())
    }

    #[test]
    fn review_product_summarize_reports_compact_health() -> Result<()> {
        let state_dir = test_temp_path("review-product-summary");
        let _report_output = run_cli(&string_args(&[
            "review-product-report",
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;

        let output = run_cli(&string_args(&[
            "review-product",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let summary: ReviewProductSummaryReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "review_product_summary.output",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(summary.command, "review-product summarize");
        assert_eq!(summary.status, "pass");
        assert_eq!(summary.schema_version, "remora.review-product-summary.v1");
        assert_eq!(summary.input_source, "sample");
        assert_eq!(summary.artifact_count, 7);
        assert_eq!(summary.surface_count, 2);
        assert_eq!(summary.declared_artifact_count, 7);
        assert_eq!(summary.present_artifact_count, 7);
        assert_eq!(summary.missing_artifact_count, 0);
        assert!(summary.missing_artifact_paths.is_empty());
        assert_eq!(
            summary.review_product_report_path,
            state_dir.join("review-product-report.json").display().to_string()
        );
        Ok(())
    }

    #[test]
    fn review_product_summarize_reports_missing_artifacts() -> Result<()> {
        let state_dir = test_temp_path("review-product-summary-missing");
        let _report_output = run_cli(&string_args(&[
            "review-product-report",
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        fs::remove_file(state_dir.join("walkthrough.json")).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.fixture",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "review-product",
            "summarize",
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let summary: ReviewProductSummaryReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "review_product_summary.output",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(summary.status, "missing-artifacts");
        assert_eq!(summary.present_artifact_count, 6);
        assert_eq!(summary.missing_artifact_count, 1);
        assert_eq!(
            summary.missing_artifact_paths,
            vec![state_dir.join("walkthrough.json").display().to_string()]
        );
        Ok(())
    }

    #[test]
    fn review_product_rejects_unknown_subcommand() -> Result<()> {
        let error = run_cli(&string_args(&["review-product", "inspect"]));
        assert!(matches!(
            error,
            Err(remora_core::Error::InvalidPolicy { field, .. }) if field == "argument"
        ));
        Ok(())
    }

    #[test]
    fn review_product_report_can_derive_from_review_orchestrate_state() -> Result<()> {
        let review_state_dir = test_temp_path("review-orchestrate-for-product");
        let output_dir = test_temp_path("review-product-from-orchestrate");
        let config_path = write_temp_json("review-product-config.json", &sample_operator_config())?;
        let input_path = write_temp_json("review-product-input.json", &sample_review_input())?;
        let _orchestration_output = run_cli(&string_args(&[
            "review-orchestrate",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &review_state_dir.display().to_string(),
            "--input",
            &input_path.display().to_string(),
        ]))?;

        let output = run_cli(&string_args(&[
            "review-product-report",
            "--state-dir",
            &output_dir.display().to_string(),
            "--review-state-dir",
            &review_state_dir.display().to_string(),
        ]))?;
        let report: ReviewProductReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "review_product_report.output",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.input_source, "review-state");

        let walkthrough: ReviewWalkthroughArtifact = read_json_file(Path::new(&report.paths.walkthrough_path))?;
        assert_eq!(walkthrough.change_request.id, "cr-7");
        assert_eq!(walkthrough.finding_ids.len(), 1);
        let analyzer_catalog: AnalyzerCatalogArtifact =
            read_json_file(Path::new(&report.paths.analyzer_catalog_path))?;
        assert_eq!(analyzer_catalog.normalized_findings.len(), 1);
        let reviewer_lifecycle: ReviewerLifecycleReport =
            read_json_file(Path::new(&report.paths.reviewer_lifecycle_path))?;
        assert!(!reviewer_lifecycle.required_reviewers_satisfied);
        Ok(())
    }

    #[test]
    fn aspen_patch_dry_run_records_request_without_token_lookup() -> Result<()> {
        let input_path = write_temp_json("aspen-patch-input.json", &sample_aspen_patch_dry_run_input())?;
        let output_dir = test_temp_path("aspen-patch-output");
        let output = run_cli(&string_args(&[
            "aspen-patch-dry-run",
            "--input",
            &input_path.display().to_string(),
            "--output-dir",
            &output_dir.display().to_string(),
        ]))?;
        let report: AspenPatchDryRunReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.aspen_patch_dry_run_report",
                reason: error.to_string(),
            }
        })?;

        assert_eq!(report.status, "ready");
        assert_eq!(report.request.repository_id, "aspen-repo-1");
        assert_eq!(report.request.base_branch, "main");
        assert_eq!(report.request.head_branch, "remora/update");
        assert!(report.result.url.starts_with("aspen://aspen-repo-1/patches/"));
        assert!(output_dir.join("aspen-patch-request.json").exists());
        assert!(output_dir.join("aspen-patch-result.json").exists());
        Ok(())
    }

    #[test]
    fn aspen_patch_dry_run_rejects_bad_mapping_before_success_artifacts() -> Result<()> {
        let mut input = sample_aspen_patch_dry_run_input();
        input.config.head_mapping.source_object_id = "3333333333333333333333333333333333333333".to_owned();
        let input_path = write_temp_json("aspen-patch-bad-input.json", &input)?;
        let output_dir = test_temp_path("aspen-patch-bad-output");
        let result = run_cli(&string_args(&[
            "aspen-patch-dry-run",
            "--input",
            &input_path.display().to_string(),
            "--output-dir",
            &output_dir.display().to_string(),
        ]));

        assert!(result.is_err(), "bad Aspen mapping should fail closed");
        let error = match result {
            Ok(output) => {
                return Err(remora_core::Error::InvalidPolicy {
                    field: "test.aspen_patch_dry_run_bad_mapping",
                    reason: format!(
                        "bad Aspen mapping unexpectedly succeeded: {output}"
                    ),
                });
            }
            Err(error) => error.to_string(),
        };
        assert!(error.contains("mapping"));
        assert!(!output_dir.join("aspen-patch-request.json").exists());
        assert!(!output_dir.join("aspen-patch-result.json").exists());
        Ok(())
    }

    #[test]
    fn aspen_patch_execute_invokes_publisher_command_and_writes_receipts() -> Result<()> {
        let input_path = write_temp_json("aspen-patch-execute-input.json", &sample_aspen_patch_dry_run_input())?;
        let output_dir = test_temp_path("aspen-patch-execute-output");
        let script = write_temp_script(
            "aspen-publisher.py",
            r#"#!/usr/bin/env sh
cat >/dev/null
printf '%s\n' '{"patch_id":"real-patch-1","handle":"aspen://aspen-repo-1/patches/real-patch-1","diagnostic":"created by command publisher"}'
"#,
        )?;
        let output = run_cli(&string_args(&[
            "aspen-patch-execute",
            "--input",
            &input_path.display().to_string(),
            "--publisher-command",
            &script.display().to_string(),
            "--output-dir",
            &output_dir.display().to_string(),
        ]))?;
        let report: AspenPatchDryRunReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.aspen_patch_execute_report",
                reason: error.to_string(),
            }
        })?;

        assert_eq!(report.command, "aspen-patch-execute");
        assert_eq!(report.status, "published");
        assert_eq!(report.result.id, "real-patch-1");
        assert_eq!(report.request.head_aspen_blake3, "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
        assert!(output_dir.join("aspen-patch-request.json").exists());
        assert!(output_dir.join("aspen-patch-result.json").exists());
        Ok(())
    }

    #[test]
    fn aspen_patch_execute_rejects_failed_publisher_command() -> Result<()> {
        let input_path = write_temp_json("aspen-patch-failed-execute-input.json", &sample_aspen_patch_dry_run_input())?;
        let output_dir = test_temp_path("aspen-patch-failed-execute-output");
        let script = write_temp_script(
            "aspen-publisher-fail.py",
            r#"#!/usr/bin/env sh
echo boom >&2
exit 2
"#,
        )?;
        let result = run_cli(&string_args(&[
            "aspen-patch-execute",
            "--input",
            &input_path.display().to_string(),
            "--publisher-command",
            &script.display().to_string(),
            "--output-dir",
            &output_dir.display().to_string(),
        ]));
        assert!(matches!(
            result,
            Err(remora_core::Error::InvalidPolicy {
                field: "aspen.command.exit_code",
                ..
            })
        ));
        assert!(!output_dir.join("aspen-patch-result.json").exists());
        Ok(())
    }

    #[test]
    fn disposable_forge_dogfood_dry_run_writes_receipts_without_token_lookup() -> Result<()> {
        let config_path = write_temp_json("disposable-operator.json", &disposable_publication_config())?;
        let lane_path = write_temp_json(
            "disposable-lane.json",
            &disposable_lane_config(DisposableForgeLaneMode::DryRun),
        )?;
        let apply_path = write_temp_json("disposable-apply.json", &successful_apply_report())?;
        let state_dir = test_temp_path("disposable-state");
        let output = run_cli(&string_args(&[
            "disposable-forge-dogfood",
            "--dry-run",
            "--lane-config",
            &lane_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--execution-report",
            &apply_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let report: DisposableForgeDogfoodReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.disposable_dogfood_report",
                reason: error.to_string(),
            }
        })?;

        assert_eq!(report.status, "ready");
        assert_eq!(report.readiness.status, DisposableForgeLaneStatus::Ready);
        assert!(report.publication_result_path.is_some());
        assert!(state_dir.join("input-config.json").exists());
        assert!(state_dir.join("git-preparation.json").exists());
        assert!(state_dir.join("pushed-ref.json").exists());
        assert!(state_dir.join("checks.json").exists());
        assert!(state_dir.join("provider-readiness.json").exists());
        assert!(state_dir.join("final-status.json").exists());
        assert!(state_dir.join("publication-result.json").exists());
        Ok(())
    }

    #[test]
    fn disposable_forge_dogfood_execute_blocks_without_mutation_flag() -> Result<()> {
        let config_path = write_temp_json("disposable-operator-blocked.json", &disposable_publication_config())?;
        let lane_path = write_temp_json(
            "disposable-lane-blocked.json",
            &disposable_lane_config(DisposableForgeLaneMode::Execute),
        )?;
        let apply_path = write_temp_json("disposable-apply-blocked.json", &successful_apply_report())?;
        let state_dir = test_temp_path("disposable-state-blocked");
        let output = run_cli(&string_args(&[
            "disposable-forge-dogfood",
            "--execute",
            "--lane-config",
            &lane_path.display().to_string(),
            "--config",
            &config_path.display().to_string(),
            "--execution-report",
            &apply_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let report: DisposableForgeDogfoodReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.disposable_dogfood_blocked_report",
                reason: error.to_string(),
            }
        })?;

        assert_eq!(report.status, "blocked");
        assert_eq!(report.readiness.status, DisposableForgeLaneStatus::Blocked);
        assert!(report.readiness.block_reasons.contains(&
            "provider-mutation-not-explicitly-allowed".to_owned()
        ));
        assert!(report.publication_block_path.is_some());
        assert!(state_dir.join("publication-block.json").exists());
        Ok(())
    }

    fn sample_schedule_config() -> OperatorConfig {
        let mut config = sample_operator_config();
        config.forge_capabilities = ForgeCapabilities::full_review_forge();
        config.update_policy.publication_mode = PublicationMode::DraftChangeRequest;
        config.schedule = ReviewSchedulePolicy {
            enabled: true,
            max_runs_per_invocation: 1,
            retention_run_count: 2,
            summary_fail_on: vec!["failed".to_owned()],
            repositories: vec![ScheduledReviewRepository {
                provider: ProviderKind::GitHub,
                forgejo: None,
                github: Some(ForgejoPublicationConfig {
                    api_base_url: "https://api.github.com".to_owned(),
                    owner: "acme".to_owned(),
                    repository: "project".to_owned(),
                    base_branch: "main".to_owned(),
                    head_branch: "remora/update".to_owned(),
                    token_env: "REMORA_GITHUB_TOKEN_NOT_SET".to_owned(),
                    max_response_bytes: 16384,
                }),
                gitlab: None,
                reasoning: None,
                reasoning_profile: None,
                summary_fail_on: Vec::new(),
                discover_open_change_requests: false,
                discovery_base_branch: None,
                discovery_limit: 0,
                change_requests: vec!["7".to_owned(), "8".to_owned()],
            }],
        };
        config
    }
