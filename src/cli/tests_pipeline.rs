    #[test]
    fn help_lists_cron_safe_commands() -> Result<()> {
        let output = run_cli(&string_args(&["help"]))?;
        assert!(output.contains("scan --root"));
        assert!(output.contains("--cargo-update-candidates"));
        assert!(output.contains("plan-from-scan --scan"));
        assert!(output.contains("apply --plan"));
        assert!(output.contains("orchestrate --plan-input"));
        assert!(output.contains("review-fetch --config"));
        assert!(output.contains("review-orchestrate --config"));
        assert!(output.contains("extraction-radar --config"));
        assert!(output.contains("tigerstyle-radar --config"));
        assert!(output.contains("tigerstyle-radar sample"));
        assert!(output.contains("radar-correlate --config"));
        assert!(output.contains("radar-correlate sample"));
        assert!(output.contains("radar-demo --output-dir"));
        assert!(output.contains("pipeline sample --output-dir"));
        assert!(output.contains("external-analysis --config"));
        assert!(output.contains("external-analysis wrap-vericoder"));
        assert!(output.contains("review-schedule --config"));
        assert!(output.contains("review --input"));
        assert!(output.contains("hermes --request <reasoning-request.json>"));
        assert!(output.contains("default CLI is clankers"));
        Ok(())
    }

    #[test]
    fn version_and_nested_help_are_operator_discoverable() -> Result<()> {
        let version = run_cli(&string_args(&["--version"]))?;
        assert!(version.starts_with("remora "));

        let pipeline_help = run_cli(&string_args(&["pipeline", "--help"]))?;
        assert!(pipeline_help.contains("pipeline run --manifest"));

        let config_help = run_cli(&string_args(&["config", "--help"]))?;
        assert!(config_help.contains("config lint --input"));
        Ok(())
    }

    #[test]
    fn pipeline_without_subcommand_prints_nested_help() -> Result<()> {
        let output = run_cli(&string_args(&["pipeline"]))?;
        assert!(output.contains("remora pipeline commands:"));
        Ok(())
    }

    #[test]
    fn unknown_top_level_option_fails_closed() {
        let result = run_cli(&string_args(&["--versoin"]));
        assert!(result.is_err(), "unknown option should fail");
        let error = result
            .err()
            .map(|error| error.to_string())
            .unwrap_or_default();
        assert!(error.contains("unsupported command `--versoin`"));
    }

    #[test]
    fn external_analysis_import_writes_report_only_artifacts() -> Result<()> {
        let state_dir = test_temp_path("remora-external-analysis-state");
        let artifact_path = test_temp_path("remora-external-analysis-artifact.json");
        let config_path = test_temp_path("remora-external-analysis-config.json");
        let _ = fs::remove_dir_all(&state_dir);
        let artifact = sample_external_analysis_artifact_json("VericoderMvp");
        fs::write(&artifact_path, artifact.to_string()).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_external_analysis_artifact",
                reason: error.to_string(),
            }
        })?;
        let config = serde_json::json!({
            "artifact_paths": [artifact_path.display().to_string()],
            "adapters": [
                {
                    "adapter_id": "vericoder-trajectory",
                    "tool_kind": "VericoderMvp",
                    "artifact_kinds": ["vericoder.trajectory-record.v1"],
                    "capabilities": ["ReadOnlyAnalysis", "ProofChecking"],
                    "advisory_label": "advisory-report-only"
                },
                {
                    "adapter_id": "tigerstyle-quality",
                    "tool_kind": "Tigerstyle",
                    "artifact_kinds": ["tigerstyle.findings.v1"],
                    "capabilities": ["ReadOnlyAnalysis", "QualityLinting"],
                    "advisory_label": "advisory-report-only"
                }
            ],
            "max_artifact_bytes": 65536
        });
        fs::write(&config_path, config.to_string()).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_external_analysis_config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "external-analysis",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;

        let report_path = state_dir.join("external-analysis-report.json");
        let input_path = state_dir.join("external-analysis-input.json");
        let report: serde_json::Value = read_json_file(&report_path)?;
        assert!(output.contains("\"command\": \"external-analysis\""));
        assert!(output.contains("\"accepted_count\": 1"));
        assert!(input_path.is_file() || output.contains("external-analysis-input.json"));
        assert_eq!(report.get("accepted_count"), Some(&serde_json::json!(1)));
        assert_eq!(report.get("observation_count"), Some(&serde_json::json!(1)));
        assert_eq!(report.get("diagnostic_count"), Some(&serde_json::json!(1)));
        assert_eq!(report.get("unsupported_count"), Some(&serde_json::json!(0)));
        assert_eq!(
            report.get("adapter_registry_count"),
            Some(&serde_json::json!(2))
        );
        assert_eq!(
            report.get("rejection_diagnostic_count"),
            Some(&serde_json::json!(0))
        );
        let input: serde_json::Value = read_json_file(&input_path)?;
        assert_eq!(
            input.get("adapter_registry_count"),
            Some(&serde_json::json!(2))
        );
        let _ = fs::remove_file(&artifact_path);
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);
        Ok(())
    }

    #[test]
    fn external_analysis_import_rejects_unsupported_tool_kind() -> Result<()> {
        let state_dir = test_temp_path("remora-external-analysis-invalid-state");
        let artifact_path = test_temp_path("remora-external-analysis-invalid-artifact.json");
        let config_path = test_temp_path("remora-external-analysis-invalid-config.json");
        let _ = fs::remove_dir_all(&state_dir);
        let artifact = sample_external_analysis_artifact_json("Unsupported");
        fs::write(&artifact_path, artifact.to_string()).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_external_analysis_artifact",
                reason: error.to_string(),
            }
        })?;
        let config = serde_json::json!({ "artifact_paths": [artifact_path.display().to_string()] });
        fs::write(&config_path, config.to_string()).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test_external_analysis_config",
                reason: error.to_string(),
            }
        })?;

        let result = run_cli(&string_args(&[
            "external-analysis",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]));

        let _ = fs::remove_file(&artifact_path);
        let _ = fs::remove_file(&config_path);
        let _ = fs::remove_dir_all(&state_dir);
        assert!(matches!(
            result,
            Err(remora_core::Error::InvalidPolicy {
                field: "external_analysis.provenance.tool_kind",
                ..
            })
        ));
        Ok(())
    }

    fn sample_external_analysis_artifact_json(tool_kind: &str) -> serde_json::Value {
        let source = serde_json::json!({
            "artifact_id": "vericoder-trajectory",
            "path": "artifacts/vericoder-trajectory.json",
            "digest": "sha256:0123456789abcdef",
            "schema_version": "vericoder.trajectory.v1"
        });
        serde_json::json!({
            "schema_version": "remora.external-analysis.v1",
            "artifact_id": "external-analysis-1",
            "provenance": {
                "tool_kind": tool_kind,
                "tool_version": "0.1.0",
                "invocation_id": "invocation-1",
                "backend_id": "vericoder-mvp",
                "profile_id": "proof-trajectory-import",
                "capabilities": ["ReadOnlyAnalysis", "ProofChecking"]
            },
            "source_artifacts": [source.clone()],
            "observations": [{
                "observation_id": "obs-1",
                "kind": "ProofTrajectory",
                "span": {
                    "repository_id": "local/repository",
                    "file_path": "src/lib.rs",
                    "start_line": 3,
                    "end_line": 5,
                    "selected_text_digest": "sha256:0123456789abcdef"
                },
                "evidence_refs": [source.clone()],
                "confidence_ppm": 900000,
                "reason_code": "proof-accepted",
                "summary": "Vericoder-style proof trajectory accepted for bounded span",
                "bounded_snippet": null
            }],
            "diagnostics": [{
                "severity": "Info",
                "reason_code": "imported",
                "message": "artifact imported",
                "evidence_ref": source.clone()
            }],
            "no_mutation": {
                "status": "Verified",
                "evidence_refs": [source],
                "reason_code": null
            }
        })
    }

    #[test]
    fn extraction_radar_writes_fixed_report_only_artifacts() -> Result<()> {
        let state_dir = test_temp_path("remora-extraction-radar-artifacts");
        let scanner_path = test_temp_path("remora-extraction-scanner.json");
        let config_path = test_temp_path("remora-extraction-radar-config.json");
        let _ = fs::remove_dir_all(&state_dir);
        let scanner_output = serde_json::json!({
            "schema_version": "remora.extraction-scanner.v1",
            "backend": "fixture-scanner",
            "clusters": [
                {
                    "cluster_id": "shared-helper",
                    "duplicated_lines": 24,
                    "duplicated_tokens": 160,
                    "similarity_ppm": 940000,
                    "regions": [
                        {
                            "repository_id": "repo-a",
                            "file_path": "src/lib.rs",
                            "language": "rust",
                            "start_line": 10,
                            "end_line": 33,
                            "line_count": 24,
                            "token_count": 80,
                            "selected_text_digest": "sha256:a"
                        },
                        {
                            "repository_id": "repo-b",
                            "file_path": "src/util.rs",
                            "language": "rust",
                            "start_line": 4,
                            "end_line": 27,
                            "line_count": 24,
                            "token_count": 80,
                            "selected_text_digest": "sha256:b"
                        }
                    ]
                },
                {
                    "cluster_id": "generated-helper",
                    "duplicated_lines": 30,
                    "duplicated_tokens": 180,
                    "similarity_ppm": 980000,
                    "regions": [
                        {
                            "repository_id": "repo-a",
                            "file_path": "src/generated/bindings.rs",
                            "language": "rust",
                            "start_line": 1,
                            "end_line": 30,
                            "line_count": 30,
                            "token_count": 90,
                            "selected_text_digest": "sha256:c"
                        },
                        {
                            "repository_id": "repo-b",
                            "file_path": "src/generated/bindings.rs",
                            "language": "rust",
                            "start_line": 1,
                            "end_line": 30,
                            "line_count": 30,
                            "token_count": 90,
                            "selected_text_digest": "sha256:d"
                        }
                    ]
                }
            ]
        });
        fs::write(&scanner_path, scanner_output.to_string()).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.scanner_output",
                reason: error.to_string(),
            }
        })?;
        let config = ExtractionRadarConfigFile {
            scanner_output_path: scanner_path.display().to_string(),
            bounds: Some(ExtractionRadarBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "extraction-radar",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let report: ExtractionRadarOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(report.stage_count, 5);
        assert!(report.reasoning_requests_path.is_some());
        assert!(report.reasoning_report_path.is_none());
        assert!(state_dir.join("extraction-radar-input.json").is_file());
        assert!(state_dir.join("extraction-candidates.json").is_file());
        assert!(state_dir.join("extraction-report.json").is_file());
        assert!(state_dir.join("extraction-dashboard.json").is_file());
        assert!(
            state_dir
                .join("extraction-reasoning-requests.json")
                .is_file()
        );

        let dashboard_path = state_dir.join("extraction-dashboard.json");
        let dashboard: ExtractionRadarDashboard = read_json_file(&dashboard_path)?;
        assert_eq!(dashboard.candidate_count, 1);
        assert_eq!(dashboard.high_confidence_extraction_count, 1);
        assert_eq!(dashboard.repo_spread, 2);
        assert_eq!(dashboard.source_artifact_paths.len(), 3);
        let generated_count = dashboard
            .excluded_cluster_counts
            .iter()
            .find(|count| count.reason == ExtractionExclusionReason::Generated)
            .ok_or_else(|| remora_core::Error::InvalidPolicy {
                field: "test.dashboard.exclusions",
                reason: "missing generated exclusion count".to_owned(),
            })?;
        assert_eq!(generated_count.count, 1);
        Ok(())
    }

    #[test]
    fn extraction_radar_reasoning_dry_run_writes_reasoning_report() -> Result<()> {
        let state_dir = test_temp_path("remora-extraction-radar-hermes-state");
        let scanner_path = test_temp_path("remora-extraction-radar-hermes-scanner.json");
        let config_path = test_temp_path("remora-extraction-radar-hermes-config.json");
        let _ = fs::remove_dir_all(&state_dir);
        let scanner_output = serde_json::json!({
            "schema_version": "remora.extraction-scanner.v1",
            "backend": "fixture-scanner",
            "clusters": [{
                "cluster_id": "shared-helper",
                "duplicated_lines": 24,
                "duplicated_tokens": 160,
                "similarity_ppm": 940000,
                "regions": [
                    {"repository_id":"repo-a","file_path":"src/lib.rs","language":"rust","start_line":10,"end_line":33,"line_count":24,"token_count":80,"selected_text_digest":"sha256:a"},
                    {"repository_id":"repo-b","file_path":"src/util.rs","language":"rust","start_line":4,"end_line":27,"line_count":24,"token_count":80,"selected_text_digest":"sha256:b"}
                ]
            }]
        });
        fs::write(&scanner_path, scanner_output.to_string()).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.scanner_output",
                reason: error.to_string(),
            }
        })?;
        let config = ExtractionRadarConfigFile {
            scanner_output_path: scanner_path.display().to_string(),
            bounds: Some(ExtractionRadarBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "extraction-radar",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--reasoning-dry-run",
            "--binary",
            "definitely-not-invoked-reasoning",
        ]))?;
        let report: ExtractionRadarOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(report.stage_count, 6);
        assert!(report.reasoning_report_path.is_some());
        let requests = fs::read_to_string(state_dir.join("extraction-reasoning-requests.json"))
            .map_err(|error| remora_core::Error::InvalidPolicy {
                field: "test.requests",
                reason: error.to_string(),
            })?;
        let reasoning = fs::read_to_string(state_dir.join("extraction-reasoning-report.json"))
            .map_err(|error| remora_core::Error::InvalidPolicy {
                field: "test.reasoning",
                reason: error.to_string(),
            })?;
        assert!(requests.contains("ClassifyExtractionCandidate"));
        assert!(requests.contains("shared-helper"));
        assert!(reasoning.contains("\"mode\": \"dry-run\""));
        assert!(reasoning.contains("was not invoked"));
        Ok(())
    }

    #[test]
    fn tigerstyle_radar_writes_fixed_report_only_artifacts() -> Result<()> {
        let root = test_temp_path("remora-tigerstyle-radar-root");
        let state_dir = test_temp_path("remora-tigerstyle-radar-state");
        let config_path = test_temp_path("remora-tigerstyle-radar-config.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(root.join("src")).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.root",
                reason: error.to_string(),
            }
        })?;
        let source_path = root.join("src/lib.rs");
        fs::write(&source_path, "pub fn value() -> u32 { 1 }\n").map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let fixture_path = root.join("tigerstyle.ndjson");
        fs::write(&fixture_path, tigerstyle_fixture_ndjson()).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.fixture",
                reason: error.to_string(),
            }
        })?;
        let before = fs::read_to_string(&source_path).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let config = TigerstyleRadarConfigFile {
            repository_root: root.display().to_string(),
            fixture_path: Some(fixture_path.display().to_string()),
            command_args: Some(vec![
                "cargo".to_owned(),
                "tigerstyle".to_owned(),
                "check".to_owned(),
                "--output-format".to_owned(),
                "json".to_owned(),
            ]),
            tool_version: Some("fixture-0.1".to_owned()),
            policy: Some(TigerstyleThresholdPolicy::smoke()),
            bounds: Some(TigerstyleRadarBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "tigerstyle-radar",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let after = fs::read_to_string(&source_path).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let report: TigerstyleRadarOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;

        assert_eq!(before, after);
        assert_eq!(report.command, "tigerstyle-radar");
        assert_eq!(report.mode, "report-only");
        assert_eq!(report.stage_count, 5);
        assert!(report.reasoning_requests_path.is_some());
        assert!(report.reasoning_report_path.is_none());
        assert!(state_dir.join("tigerstyle-radar-input.json").is_file());
        assert!(state_dir.join("tigerstyle-findings.json").is_file());
        assert!(state_dir.join("tigerstyle-report.json").is_file());
        assert!(state_dir.join("tigerstyle-dashboard.json").is_file());
        assert!(
            state_dir
                .join("tigerstyle-reasoning-requests.json")
                .is_file()
        );
        assert!(!state_dir.join("tigerstyle-reasoning-report.json").exists());
        assert!(!root.join("tigerstyle-report.json").exists());

        let findings: TigerstyleFindingsArtifact =
            read_json_file(&state_dir.join("tigerstyle-findings.json"))?;
        let dashboard: TigerstyleRadarDashboard =
            read_json_file(&state_dir.join("tigerstyle-dashboard.json"))?;
        assert_eq!(findings.finding_count, 2);
        assert_eq!(dashboard.finding_count, 2);
        assert_eq!(dashboard.error_count, 1);
        assert_eq!(dashboard.warning_count, 1);
        assert_eq!(dashboard.source_artifact_paths.len(), 3);
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    #[test]
    fn radar_demo_writes_end_to_end_fixture_directory() -> Result<()> {
        let root = test_temp_path("remora-radar-demo-fixture");
        let _ = fs::remove_dir_all(&root);

        let output = run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let report: RadarDemoReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.radar_demo_report",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.command, "radar-demo");
        assert_eq!(report.mode, "write");
        assert_eq!(report.external_source, "normalized");
        assert_eq!(report.config_paths.len(), 5);
        assert!(report.run_reports.is_empty());
        assert!(root.join("README.md").exists());
        assert!(root.join("fixtures/repo-a/src/lib.rs").exists());

        let extraction_config = root.join("configs/extraction-radar.json");
        let tigerstyle_config = root.join("configs/tigerstyle-radar.json");
        let external_config = root.join("configs/external-analysis.json");
        let radar_config = root.join("configs/radar-correlate.json");
        let extraction_state = root.join("state/extraction");
        let tigerstyle_state = root.join("state/tigerstyle");
        let external_state = root.join("state/external");
        let radar_state = root.join("state/radar");

        let _ = run_cli(&string_args(&[
            "extraction-radar",
            "--config",
            &extraction_config.display().to_string(),
            "--state-dir",
            &extraction_state.display().to_string(),
            "--reasoning-dry-run",
        ]))?;
        let _ = run_cli(&string_args(&[
            "tigerstyle-radar",
            "--config",
            &tigerstyle_config.display().to_string(),
            "--state-dir",
            &tigerstyle_state.display().to_string(),
            "--reasoning-dry-run",
        ]))?;
        let _ = run_cli(&string_args(&[
            "external-analysis",
            "--config",
            &external_config.display().to_string(),
            "--state-dir",
            &external_state.display().to_string(),
        ]))?;
        let _ = run_cli(&string_args(&[
            "radar-correlate",
            "--config",
            &radar_config.display().to_string(),
            "--state-dir",
            &radar_state.display().to_string(),
            "--reasoning-dry-run",
        ]))?;

        let correlation: serde_json::Value =
            read_json_file(&radar_state.join("radar-correlation-report.json"))?;
        let dashboard =
            correlation
                .get("dashboard")
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.radar_demo_dashboard",
                    reason: "missing dashboard".to_owned(),
                })?;
        assert_eq!(
            dashboard
                .get("overlap_count")
                .and_then(serde_json::Value::as_u64),
            Some(2)
        );
        assert_eq!(
            correlation
                .get("external_correlations")
                .and_then(serde_json::Value::as_array)
                .map(Vec::len),
            Some(1)
        );
        Ok(())
    }

    #[test]
    fn radar_demo_run_executes_end_to_end_pipeline() -> Result<()> {
        let root = test_temp_path("remora-radar-demo-run-fixture");
        let _ = fs::remove_dir_all(&root);
        let output = run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
            "--run",
        ]))?;
        let report: RadarDemoReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.radar_demo_run_report",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.mode, "run");
        assert_eq!(report.run_reports.len(), 4);
        assert!(
            root.join("state/extraction/extraction-report.json")
                .is_file()
        );
        assert!(
            root.join("state/tigerstyle/tigerstyle-report.json")
                .is_file()
        );
        assert!(
            root.join("state/external/external-analysis-report.json")
                .is_file()
        );

        let correlation: serde_json::Value =
            read_json_file(&root.join("state/radar/radar-correlation-report.json"))?;
        let dashboard =
            correlation
                .get("dashboard")
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.radar_demo_run_dashboard",
                    reason: "missing dashboard".to_owned(),
                })?;
        assert_eq!(
            dashboard
                .get("overlap_count")
                .and_then(serde_json::Value::as_u64),
            Some(2)
        );
        assert_eq!(
            correlation
                .get("external_correlations")
                .and_then(serde_json::Value::as_array)
                .map(Vec::len),
            Some(1)
        );
        Ok(())
    }

    #[test]
    fn radar_demo_vericoder_wrapper_run_executes_wrapper_handoff() -> Result<()> {
        let root = test_temp_path("remora-radar-demo-vericoder-run-fixture");
        let _ = fs::remove_dir_all(&root);
        let output = run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
            "--external-source",
            "vericoder-wrapper",
            "--run",
        ]))?;
        let report: RadarDemoReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.radar_demo_vericoder_run_report",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.mode, "run");
        assert_eq!(report.external_source, "vericoder-wrapper");
        assert_eq!(report.run_reports.len(), 5);
        assert!(
            report
                .run_reports
                .iter()
                .any(|entry| entry.command == "external-analysis wrap-vericoder")
        );
        assert!(
            root.join("fixtures/vericoder-trajectory-record.json")
                .is_file()
        );
        assert!(
            root.join("fixtures/external-analysis-artifact.json")
                .is_file()
        );
        assert!(
            root.join("state/external/vericoder-wrap-report.json")
                .is_file()
        );

        let wrapper_report: serde_json::Value =
            read_json_file(&root.join("state/external/vericoder-wrap-report.json"))?;
        assert_eq!(
            wrapper_report
                .get("status")
                .and_then(serde_json::Value::as_str),
            Some("ok")
        );
        let wrapped_artifact: serde_json::Value =
            read_json_file(&root.join("fixtures/external-analysis-artifact.json"))?;
        assert_eq!(
            wrapped_artifact
                .get("provenance")
                .and_then(|value| value.get("tool_kind"))
                .and_then(serde_json::Value::as_str),
            Some("VericoderMvp")
        );

        let correlation: serde_json::Value =
            read_json_file(&root.join("state/radar/radar-correlation-report.json"))?;
        assert_eq!(
            correlation
                .get("external_correlations")
                .and_then(serde_json::Value::as_array)
                .map(Vec::len),
            Some(1)
        );
        let reasons = correlation
            .get("external_correlations")
            .and_then(serde_json::Value::as_array)
            .and_then(|items| items.first())
            .and_then(|item| item.get("match_reasons"))
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| remora_core::Error::InvalidPolicy {
                field: "test.radar_demo_vericoder_match_reasons",
                reason: "missing external correlation reasons".to_owned(),
            })?;
        assert!(reasons.iter().any(|reason| reason == "SpanOverlap"));
        assert!(reasons.iter().any(|reason| reason == "SelectedTextDigest"));

        let dashboard: serde_json::Value =
            read_json_file(&root.join("state/radar/radar-correlation-dashboard.json"))?;
        assert_eq!(
            dashboard
                .get("external_observation_count")
                .and_then(serde_json::Value::as_u64),
            Some(1)
        );
        assert_eq!(
            dashboard
                .get("external_correlation_count")
                .and_then(serde_json::Value::as_u64),
            Some(1)
        );
        assert_eq!(
            dashboard
                .get("external_correlated_candidate_count")
                .and_then(serde_json::Value::as_u64),
            Some(1)
        );
        let external_tool_counts = dashboard
            .get("external_counts_by_tool_kind")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| remora_core::Error::InvalidPolicy {
                field: "test.radar_demo_external_tool_counts",
                reason: "missing external tool counts".to_owned(),
            })?;
        assert!(external_tool_counts.iter().any(|entry| {
            entry.get("key").and_then(serde_json::Value::as_str) == Some("VericoderMvp")
                && entry.get("count").and_then(serde_json::Value::as_u64) == Some(1)
        }));
        Ok(())
    }

    #[test]
    fn config_lint_accepts_demo_radar_pipeline_configs() -> Result<()> {
        let root = test_temp_path("remora-config-lint-demo-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
            "--run",
        ]))?;

        for (kind, path) in [
            (
                "extraction-radar",
                root.join("configs/extraction-radar.json"),
            ),
            (
                "tigerstyle-radar",
                root.join("configs/tigerstyle-radar.json"),
            ),
            (
                "external-analysis",
                root.join("configs/external-analysis.json"),
            ),
            ("radar-correlate", root.join("configs/radar-correlate.json")),
        ] {
            let output = run_cli(&string_args(&[
                "config",
                "lint",
                "--kind",
                kind,
                "--input",
                &path.display().to_string(),
            ]))?;
            let report: ConfigLintReport = serde_json::from_str(&output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.config_lint_report",
                    reason: error.to_string(),
                }
            })?;
            assert_eq!(report.command, "config lint");
            assert_eq!(report.kind, kind);
            assert_eq!(report.status, "ok");
            assert_eq!(report.diagnostic_count, 0);
            assert!(report.diagnostics.is_empty());
        }
        Ok(())
    }

    #[test]
    fn config_lint_accepts_native_forge_provider_examples() -> Result<()> {
        let root = test_temp_path("native-forge-provider-config-lint");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test.native_forge_provider_dir",
            reason: error.to_string(),
        })?;
        for (kind, descriptor) in [
            (
                "http",
                ForgeProviderDescriptor::http_api(ForgeKind::GitHub, GitTransportKind::Https)?,
            ),
            ("aspen", ForgeProviderDescriptor::aspen(GitTransportKind::AspenRemoteHelper)),
            ("git-only", ForgeProviderDescriptor::git_only(GitTransportKind::Ssh)),
        ] {
            let path = root.join(format!("{kind}.json"));
            write_json_file(&path, &descriptor)?;
            let output = run_cli(&string_args(&[
                "config",
                "lint",
                "--kind",
                "forge-provider",
                "--input",
                &path.display().to_string(),
            ]))?;
            let report: ConfigLintReport = serde_json::from_str(&output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.native_forge_config_lint_report",
                    reason: error.to_string(),
                }
            })?;
            assert_eq!(report.kind, "forge-provider");
            assert_eq!(report.status, "ok");
            assert_eq!(report.diagnostic_count, 0);
        }
        Ok(())
    }

    #[test]
    fn config_lint_rejects_http_provider_requiring_aspen_mapping() -> Result<()> {
        let root = test_temp_path("http-provider-aspen-mapping-rejection");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test.http_provider_rejection_dir",
            reason: error.to_string(),
        })?;
        let mut descriptor =
            ForgeProviderDescriptor::http_api(ForgeKind::Forgejo, GitTransportKind::Https)?;
        descriptor.requires_object_id_mapping = true;
        let path = root.join("http-provider-invalid.json");
        let report_path = root.join("report.json");
        write_json_file(&path, &descriptor)?;

        let result = run_cli(&string_args(&[
            "config",
            "lint",
            "--kind",
            "forge-provider",
            "--input",
            &path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
        ]));
        let Err(error) = result else {
            return invalid_policy(
                "test.http_provider_requiring_aspen_mapping",
                "HTTP provider requiring Aspen mapping unexpectedly passed config lint",
            );
        };
        assert!(
            error
                .to_string()
                .contains("HTTP API providers must not require Aspen object mapping")
        );
        let report: ConfigLintReport = read_json_file(&report_path)?;
        assert_eq!(report.kind, "forge-provider");
        assert_eq!(report.status, "error");
        assert_eq!(report.diagnostic_count, 1);
        Ok(())
    }


    #[test]
    fn pipeline_contracts_reports_nickel_manifest_contract() -> Result<()> {
        let output = run_cli(&string_args(&["pipeline", "contracts"]))?;
        let report: PipelineContractsReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_contracts_report",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.command, "pipeline contracts");
        assert_eq!(report.status, "available");
        assert_eq!(report.schema_version, "remora.nickel-pipeline.v1");
        assert_eq!(report.template_path, "config/remora/pipeline-default.ncl");
        assert_eq!(report.manifest_field, "manifest");
        assert_eq!(report.stage_count, 4);
        assert_eq!(report.contract_authority.owner, "nickel");
        assert_eq!(report.contract_authority.mode, "nickel-only");
        assert!(report
            .contract_authority
            .prohibited_parallel_formats
            .iter()
            .any(|format| format == "json-schema"));
        assert_eq!(
            report.nickel_export_command,
            "nickel export config/remora/pipeline-default.ncl --field manifest"
        );
        Ok(())
    }

    #[test]
    fn pipeline_contracts_rejects_arguments() -> Result<()> {
        let error = run_cli(&string_args(&["pipeline", "contracts", "--manifest", "tmp"]));
        let Err(error) = error else {
            return invalid_policy(
                "test.pipeline_contracts_arguments",
                "pipeline contracts unexpectedly accepted arguments",
            );
        };
        assert!(error.to_string().contains("pipeline contracts accepts no arguments"));
        Ok(())
    }

    #[test]
    fn pipeline_lint_rejects_invalid_contract_authority() -> Result<()> {
        let root = test_temp_path("remora-pipeline-invalid-authority");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("configs")).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_invalid_authority_dir",
                reason: error.to_string(),
            }
        })?;
        let manifest_path = root.join("configs/pipeline-manifest.json");
        write_json_file(
            &manifest_path,
            &serde_json::json!({
                "schema_version": "remora.nickel-pipeline.v1",
                "contract_authority": {
                    "owner": "rust",
                    "mode": "nickel-only",
                    "prohibited_parallel_formats": ["json-schema"]
                },
                "state_dir": root.join("state"),
                "config_exports": [],
                "lint_order": []
            }),
        )?;
        let report_path = root.join("configs/pipeline-lint-report.json");
        let lint_result = run_cli(&string_args(&[
            "pipeline",
            "lint",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
        ]));
        let Err(error) = lint_result else {
            return invalid_policy(
                "test.pipeline_invalid_authority",
                "invalid contract authority unexpectedly passed pipeline lint",
            );
        };
        assert!(error.to_string().contains("contract authority owner must be nickel"));
        let report: PipelineLintReport = read_json_file(&report_path)?;
        assert_eq!(report.status, "error");
        assert_eq!(report.stage_count, 0);
        assert_eq!(report.diagnostic_count, 1);
        let diagnostic = report.diagnostics.first().ok_or_else(|| remora_core::Error::InvalidPolicy {
            field: "test.pipeline_invalid_authority_diagnostic",
            reason: "expected contract authority diagnostic".to_owned(),
        })?;
        assert_eq!(diagnostic.field, "pipeline_lint.contract_authority");
        Ok(())
    }

    #[test]
    fn pipeline_lint_accepts_demo_manifest() -> Result<()> {
        let root = test_temp_path("remora-pipeline-lint-demo-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
            "--run",
        ]))?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        let report_path = root.join("configs/pipeline-lint-report.json");

        let output = run_cli(&string_args(&[
            "pipeline",
            "lint",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
        ]))?;
        let stdout_report: PipelineLintReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_lint_report",
                reason: error.to_string(),
            }
        })?;
        let file_report: PipelineLintReport = read_json_file(&report_path)?;
        assert_eq!(stdout_report, file_report);
        assert_eq!(stdout_report.command, "pipeline lint");
        assert_eq!(stdout_report.status, "ok");
        assert_eq!(stdout_report.stage_count, 4);
        assert_eq!(stdout_report.diagnostic_count, 0);
        assert!(stdout_report.diagnostics.is_empty());
        assert!(
            stdout_report
                .stages
                .iter()
                .all(|stage| stage.status == "ok")
        );
        Ok(())
    }

    #[test]
    fn pipeline_lint_rejects_manifest_order_export_mismatch() -> Result<()> {
        let root = test_temp_path("remora-pipeline-lint-mismatch-manifest");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("configs")).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_lint_manifest_dir",
                reason: error.to_string(),
            }
        })?;
        let manifest_path = root.join("configs/pipeline-manifest.json");
        write_json_file(
            &manifest_path,
            &serde_json::json!({
                "schema_version": "remora.nickel-pipeline.v1",
                "contract_authority": {
                    "owner": "nickel",
                    "mode": "nickel-only",
                    "policy": "external pipeline/dashboard-facing contracts are declared in Nickel",
                    "prohibited_parallel_formats": ["json-schema"]
                },
                "state_dir": root.join("state"),
                "config_exports": [
                    { "kind": "extraction-radar", "field": "configs.extraction_radar", "path": root.join("configs/extraction-radar.json") }
                ],
                "lint_order": ["extraction-radar", "radar-correlate"]
            }),
        )?;
        let report_path = root.join("configs/pipeline-lint-report.json");
        let lint_result = run_cli(&string_args(&[
            "pipeline",
            "lint",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
        ]));
        let Err(error) = lint_result else {
            return invalid_policy(
                "test.pipeline_lint_manifest_mismatch",
                "manifest mismatch unexpectedly passed pipeline lint",
            );
        };
        assert!(error.to_string().contains("missing pipeline export"));
        let report: PipelineLintReport = read_json_file(&report_path)?;
        assert_eq!(report.status, "error");
        assert_eq!(report.stage_count, 0);
        assert_eq!(report.diagnostic_count, 1);
        let diagnostic =
            report
                .diagnostics
                .first()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_lint_manifest_diagnostic",
                    reason: "expected manifest diagnostic".to_owned(),
                })?;
        assert_eq!(diagnostic.field, "pipeline_lint.lint_order");
        let sarif_path = root.join("configs/pipeline-lint-report.sarif");
        let sarif_output = run_cli(&string_args(&[
            "pipeline",
            "sarif",
            "--input",
            &report_path.display().to_string(),
            "--output",
            &sarif_path.display().to_string(),
        ]))?;
        let sarif: serde_json::Value = serde_json::from_str(&sarif_output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_lint_sarif",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(sarif.get("version"), Some(&serde_json::json!("2.1.0")));
        assert_eq!(
            sarif.pointer("/runs/0/properties/diagnosticCount"),
            Some(&serde_json::json!(1))
        );
        assert_eq!(
            sarif.pointer("/runs/0/results/0/ruleId"),
            Some(&serde_json::json!("validation_error"))
        );
        assert!(sarif_path.exists());
        Ok(())
    }

    #[test]
    fn pipeline_lint_rejects_unsupported_manifest_schema() -> Result<()> {
        let root = test_temp_path("remora-pipeline-lint-unsupported-schema");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("configs")).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_lint_schema_dir",
                reason: error.to_string(),
            }
        })?;
        let manifest_path = root.join("configs/pipeline-manifest.json");
        write_json_file(
            &manifest_path,
            &serde_json::json!({
                "schema_version": "remora.nickel-pipeline.v0",
                "contract_authority": {
                    "owner": "nickel",
                    "mode": "nickel-only",
                    "policy": "external pipeline/dashboard-facing contracts are declared in Nickel",
                    "prohibited_parallel_formats": ["json-schema"]
                },
                "config_exports": [],
                "lint_order": []
            }),
        )?;
        let report_path = root.join("configs/pipeline-lint-report.json");
        let lint_result = run_cli(&string_args(&[
            "pipeline",
            "lint",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
        ]));
        let Err(error) = lint_result else {
            return invalid_policy(
                "test.pipeline_lint_unsupported_schema",
                "unsupported schema unexpectedly passed pipeline lint",
            );
        };
        assert!(
            error
                .to_string()
                .contains("unsupported pipeline manifest schema")
        );
        let report: PipelineLintReport = read_json_file(&report_path)?;
        assert_eq!(report.status, "error");
        assert_eq!(report.stage_count, 0);
        assert_eq!(report.diagnostic_count, 1);
        let diagnostic =
            report
                .diagnostics
                .first()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_lint_schema_diagnostic",
                    reason: "expected schema diagnostic".to_owned(),
                })?;
        assert_eq!(diagnostic.field, "pipeline_lint.schema_version");
        Ok(())
    }

    #[test]
    fn pipeline_lint_preserves_stage_diagnostics() -> Result<()> {
        let root = test_temp_path("remora-pipeline-lint-stage-diagnostic");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
            "--run",
        ]))?;
        let radar_config_path = root.join("configs/radar-correlate.json");
        let mut config: RadarCorrelateConfigFile = read_json_file(&radar_config_path)?;
        config.extraction_candidates_path = root
            .join("state/tigerstyle/tigerstyle-findings.json")
            .display()
            .to_string();
        write_json_file(&radar_config_path, &config)?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        let report_path = root.join("configs/pipeline-lint-stage-diagnostic.json");

        let lint_result = run_cli(&string_args(&[
            "pipeline",
            "lint",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
        ]));
        let Err(error) = lint_result else {
            return invalid_policy(
                "test.pipeline_lint_stage_diagnostic",
                "stage diagnostic unexpectedly passed pipeline lint",
            );
        };
        assert!(error.to_string().contains("artifact kind mismatch"));
        let report: PipelineLintReport = read_json_file(&report_path)?;
        assert_eq!(report.status, "error");
        assert_eq!(report.stage_count, 4);
        assert_eq!(report.diagnostic_count, 1);
        let diagnostic =
            report
                .diagnostics
                .first()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_lint_stage_diagnostic_report",
                    reason: "expected stage diagnostic".to_owned(),
                })?;
        assert_eq!(diagnostic.code, "artifact_kind_mismatch");
        assert_eq!(
            diagnostic.field,
            "radar_correlation.extraction_candidates_path"
        );
        assert_eq!(
            diagnostic.artifact_role.as_deref(),
            Some("extraction_candidates")
        );
        Ok(())
    }

    #[test]
    fn pipeline_run_executes_demo_manifest_in_order() -> Result<()> {
        let root = test_temp_path("remora-pipeline-run-demo-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        let report_path = root.join("configs/pipeline-run-report.json");
        let junit_path = root.join("configs/pipeline-run-report.xml");

        let output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
            "--junit-output",
            &junit_path.display().to_string(),
        ]))?;
        let stdout_report: PipelineRunReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_run_report",
                reason: error.to_string(),
            }
        })?;
        let file_report: PipelineRunReport = read_json_file(&report_path)?;
        assert_eq!(stdout_report, file_report);
        assert_eq!(stdout_report.command, "pipeline run");
        assert_eq!(stdout_report.status, "ok");
        assert_eq!(stdout_report.stage_count, 4);
        assert_eq!(stdout_report.skipped_stage_count, 0);
        assert_eq!(stdout_report.diagnostic_count, 0);
        assert_eq!(
            stdout_report
                .lint_report
                .as_ref()
                .map(|report| report.status.as_str()),
            Some("ok")
        );
        assert!(
            stdout_report
                .stages
                .iter()
                .all(|stage| stage.status == "ok")
        );
        assert!(
            root.join("state/extraction/extraction-report.json")
                .is_file()
        );
        assert!(
            root.join("state/tigerstyle/tigerstyle-report.json")
                .is_file()
        );
        assert!(
            root.join("state/external/external-analysis-report.json")
                .is_file()
        );
        assert!(
            root.join("state/radar/radar-correlation-report.json")
                .is_file()
        );
        let junit = fs::read_to_string(&junit_path).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_run_junit_read",
                reason: error.to_string(),
            }
        })?;
        assert!(junit.contains("<testsuite name=\"remora.pipeline.run\" tests=\"4\" failures=\"0\" skipped=\"0\" errors=\"0\">"));
        assert!(
            junit.contains("<testcase classname=\"remora.pipeline\" name=\"extraction-radar\"")
        );
        assert!(junit.contains("<property name=\"manifest_path\""));

        let text_summary = run_cli(&string_args(&[
            "pipeline",
            "summarize",
            "--input",
            &report_path.display().to_string(),
        ]))?;
        assert!(
            text_summary
                .contains("pipeline run: status=ok stages=4 skipped=0 failed=0 diagnostics=0")
        );
        assert!(text_summary.contains("stage extraction-radar: status=ok"));
        let json_summary_output = run_cli(&string_args(&[
            "pipeline",
            "summarize",
            "--input",
            &report_path.display().to_string(),
            "--format",
            "json",
        ]))?;
        let json_summary: PipelineRunSummary =
            serde_json::from_str(&json_summary_output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_summary_json",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(json_summary.command, "pipeline summarize");
        assert_eq!(json_summary.source_status, "ok");
        assert_eq!(json_summary.stage_count, 4);
        assert_eq!(json_summary.failed_stage_count, 0);
        Ok(())
    }

    #[test]
    fn pipeline_run_resume_skips_existing_stage_reports() -> Result<()> {
        let root = test_temp_path("remora-pipeline-run-resume-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        let first_report_path = root.join("configs/pipeline-run-first.json");
        let resume_report_path = root.join("configs/pipeline-run-resume.json");
        let resume_junit_path = root.join("configs/pipeline-run-resume.xml");

        let first_output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &first_report_path.display().to_string(),
        ]))?;
        let first_report: PipelineRunReport =
            serde_json::from_str(&first_output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_first_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(first_report.status, "ok");
        assert_eq!(first_report.skipped_stage_count, 0);

        let resume_output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &resume_report_path.display().to_string(),
            "--junit-output",
            &resume_junit_path.display().to_string(),
            "--resume",
        ]))?;
        let resume_report: PipelineRunReport =
            serde_json::from_str(&resume_output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(resume_report.status, "ok");
        assert_eq!(resume_report.stage_count, 4);
        assert_eq!(resume_report.skipped_stage_count, 4);
        assert!(
            resume_report
                .stages
                .iter()
                .all(|stage| stage.status == "skipped")
        );
        assert!(
            resume_report
                .stages
                .iter()
                .all(|stage| stage.report_path.is_some())
        );
        let resume_junit = fs::read_to_string(&resume_junit_path).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_run_resume_junit_read",
                reason: error.to_string(),
            }
        })?;
        assert!(resume_junit.contains("tests=\"4\" failures=\"0\" skipped=\"4\""));
        assert_eq!(resume_junit.matches("<skipped message=").count(), 4);
        let resume_summary = run_cli(&string_args(&[
            "pipeline",
            "summarize",
            "--input",
            &resume_report_path.display().to_string(),
        ]))?;
        assert!(
            resume_summary
                .contains("pipeline run: status=ok stages=4 skipped=4 failed=0 diagnostics=0")
        );
        assert_eq!(resume_summary.matches("status=skipped").count(), 4);

        let plain_output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &root
                .join("configs/pipeline-run-no-resume.json")
                .display()
                .to_string(),
        ]))?;
        let plain_report: PipelineRunReport =
            serde_json::from_str(&plain_output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_no_resume_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(plain_report.status, "ok");
        assert_eq!(plain_report.skipped_stage_count, 0);
        Ok(())
    }

    #[test]
    fn pipeline_run_resume_reexecutes_invalid_stage_report() -> Result<()> {
        let root = test_temp_path("remora-pipeline-run-resume-invalid-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
        ]))?;

        std::thread::sleep(std::time::Duration::from_secs(1));
        fs::write(
            root.join("state/extraction/extraction-report.json"),
            "{\"command\":\"wrong-stage\"}\n",
        )
        .map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test.pipeline_run_resume_invalid_report_write",
            reason: error.to_string(),
        })?;

        let resume_output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--resume",
        ]))?;
        let resume_report: PipelineRunReport =
            serde_json::from_str(&resume_output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_invalid_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(resume_report.status, "ok");
        assert_eq!(resume_report.stage_count, 4);
        assert_eq!(resume_report.skipped_stage_count, 2);
        let first_stage =
            resume_report
                .stages
                .first()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_invalid_first_stage",
                    reason: "expected first stage".to_owned(),
                })?;
        assert_eq!(first_stage.kind, "extraction-radar");
        assert_eq!(first_stage.status, "ok");
        let radar_stage =
            resume_report
                .stages
                .last()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_invalid_radar_stage",
                    reason: "expected radar stage".to_owned(),
                })?;
        assert_eq!(radar_stage.kind, "radar-correlate");
        assert_eq!(radar_stage.status, "ok");
        assert!(
            resume_report
                .stages
                .iter()
                .skip(1)
                .take(2)
                .all(|stage| stage.status == "skipped")
        );
        Ok(())
    }

    #[test]
    fn pipeline_run_resume_reexecutes_stale_stage_report() -> Result<()> {
        let root = test_temp_path("remora-pipeline-run-resume-stale-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
        ]))?;

        let extraction_config_path = root.join("configs/extraction-radar.json");
        let config: ExtractionRadarConfigFile = read_json_file(&extraction_config_path)?;
        std::thread::sleep(std::time::Duration::from_secs(1));
        write_json_file(&extraction_config_path, &config)?;

        let resume_output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--resume",
        ]))?;
        let resume_report: PipelineRunReport =
            serde_json::from_str(&resume_output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(resume_report.status, "ok");
        assert_eq!(resume_report.skipped_stage_count, 2);
        let first_stage =
            resume_report
                .stages
                .first()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_first_stage",
                    reason: "expected first stage".to_owned(),
                })?;
        assert_eq!(first_stage.status, "ok");
        let last_stage =
            resume_report
                .stages
                .last()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_last_stage",
                    reason: "expected last stage".to_owned(),
                })?;
        assert_eq!(last_stage.kind, "radar-correlate");
        assert_eq!(last_stage.status, "ok");
        Ok(())
    }

    #[test]
    fn pipeline_run_resume_reexecutes_when_stage_input_artifact_is_newer() -> Result<()> {
        let root = test_temp_path("remora-pipeline-run-resume-stale-input-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
        ]))?;

        let scanner_artifact_path = root.join("fixtures/extraction-scanner.json");
        let scanner_artifact = fs::read_to_string(&scanner_artifact_path).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_run_resume_stale_input_read",
                reason: error.to_string(),
            }
        })?;
        std::thread::sleep(std::time::Duration::from_secs(1));
        fs::write(&scanner_artifact_path, scanner_artifact).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_run_resume_stale_input_write",
                reason: error.to_string(),
            }
        })?;

        let resume_output = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--resume",
        ]))?;
        let resume_report: PipelineRunReport =
            serde_json::from_str(&resume_output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_input_report",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(resume_report.status, "ok");
        assert_eq!(resume_report.skipped_stage_count, 2);
        let extraction_stage =
            resume_report
                .stages
                .first()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_input_extraction_stage",
                    reason: "expected extraction stage".to_owned(),
                })?;
        let tigerstyle_stage =
            resume_report
                .stages
                .get(1)
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_input_tigerstyle_stage",
                    reason: "expected tigerstyle stage".to_owned(),
                })?;
        let external_stage =
            resume_report
                .stages
                .get(2)
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_input_external_stage",
                    reason: "expected external stage".to_owned(),
                })?;
        let radar_stage =
            resume_report
                .stages
                .get(3)
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_resume_stale_input_radar_stage",
                    reason: "expected radar stage".to_owned(),
                })?;
        assert_eq!(extraction_stage.kind, "extraction-radar");
        assert_eq!(extraction_stage.status, "ok");
        assert_eq!(radar_stage.kind, "radar-correlate");
        assert_eq!(radar_stage.status, "ok");
        assert_eq!(tigerstyle_stage.status, "skipped");
        assert_eq!(external_stage.status, "skipped");
        Ok(())
    }

    #[test]
    fn pipeline_run_lint_failure_prevents_stage_execution() -> Result<()> {
        let root = test_temp_path("remora-pipeline-run-lint-failure");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        fs::remove_file(root.join("fixtures/extraction-scanner.json")).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_run_remove_fixture",
                reason: error.to_string(),
            }
        })?;
        let manifest_path = write_pipeline_lint_test_manifest(&root)?;
        let report_path = root.join("configs/pipeline-run-lint-failure.json");
        let junit_path = root.join("configs/pipeline-run-lint-failure.xml");

        let run_result = run_cli(&string_args(&[
            "pipeline",
            "run",
            "--manifest",
            &manifest_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
            "--junit-output",
            &junit_path.display().to_string(),
        ]));
        let Err(error) = run_result else {
            return invalid_policy(
                "test.pipeline_run_lint_failure",
                "pipeline run unexpectedly succeeded after lint failure",
            );
        };
        assert!(error.to_string().contains("extraction"));
        let report: PipelineRunReport = read_json_file(&report_path)?;
        assert_eq!(report.status, "error");
        assert_eq!(report.stage_count, 1);
        let first_stage =
            report
                .stages
                .first()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.pipeline_run_lint_failure_stage",
                    reason: "expected lint failure stage".to_owned(),
                })?;
        assert_eq!(first_stage.status, "lint-error");
        let junit = fs::read_to_string(&junit_path).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_run_lint_failure_junit_read",
                reason: error.to_string(),
            }
        })?;
        assert!(junit.contains("tests=\"1\" failures=\"1\" skipped=\"0\""));
        assert!(junit.contains("<failure message=\"lint-error\""));
        let summary_path = root.join("configs/pipeline-run-lint-failure-summary.txt");
        let summarize_result = run_cli(&string_args(&[
            "pipeline",
            "summarize",
            "--input",
            &report_path.display().to_string(),
            "--output",
            &summary_path.display().to_string(),
        ]));
        let Err(summary_error) = summarize_result else {
            return invalid_policy(
                "test.pipeline_run_failure_summary_status",
                "summarize unexpectedly succeeded for failed run",
            );
        };
        assert!(summary_error.to_string().contains("status=error"));
        let summary_text = fs::read_to_string(&summary_path).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_run_failure_summary_read",
                reason: error.to_string(),
            }
        })?;
        assert!(summary_text.contains("pipeline run: status=error stages=1 skipped=0 failed=1"));
        assert!(summary_text.contains("stage extraction-radar: status=lint-error"));
        let sarif_output = run_cli(&string_args(&[
            "pipeline",
            "sarif",
            "--input",
            &report_path.display().to_string(),
        ]))?;
        let sarif: serde_json::Value = serde_json::from_str(&sarif_output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_run_sarif",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(
            sarif.pointer("/runs/0/properties/sourceStatus"),
            Some(&serde_json::json!("error"))
        );
        assert_eq!(
            sarif.pointer("/runs/0/results/0/properties/sourceCommand"),
            Some(&serde_json::json!("pipeline run"))
        );
        assert!(
            !root
                .join("state/extraction/extraction-report.json")
                .exists()
        );
        Ok(())
    }

    fn write_pipeline_lint_test_manifest(root: &Path) -> Result<PathBuf> {
        let manifest_path = root.join("configs/pipeline-manifest.json");
        write_json_file(
            &manifest_path,
            &serde_json::json!({
                "schema_version": "remora.nickel-pipeline.v1",
                "contract_authority": {
                    "owner": "nickel",
                    "mode": "nickel-only",
                    "policy": "external pipeline/dashboard-facing contracts are declared in Nickel",
                    "prohibited_parallel_formats": ["json-schema"]
                },
                "state_dir": root.join("state"),
                "config_exports": [
                    { "kind": "extraction-radar", "field": "configs.extraction_radar", "path": root.join("configs/extraction-radar.json") },
                    { "kind": "tigerstyle-radar", "field": "configs.tigerstyle_radar", "path": root.join("configs/tigerstyle-radar.json") },
                    { "kind": "external-analysis", "field": "configs.external_analysis", "path": root.join("configs/external-analysis.json") },
                    { "kind": "radar-correlate", "field": "configs.radar_correlate", "path": root.join("configs/radar-correlate.json") }
                ],
                "lint_order": ["extraction-radar", "tigerstyle-radar", "external-analysis", "radar-correlate"]
            }),
        )?;
        Ok(manifest_path)
    }

    #[test]
    fn config_lint_rejects_stale_tigerstyle_policy_fields() -> Result<()> {
        let config_path = test_temp_path("remora-config-lint-stale-tigerstyle.json");
        fs::write(
            &config_path,
            serde_json::json!({
                "repository_root": "/tmp/remora-demo",
                "policy": {
                    "profile": "BoundaryFirst",
                    "fail_on_error_count": 1,
                    "fail_on_warning_count": 3
                }
            })
            .to_string(),
        )
        .map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test.config_lint_stale_config",
            reason: error.to_string(),
        })?;

        let lint_result = run_cli(&string_args(&[
            "config",
            "lint",
            "--kind",
            "tigerstyle-radar",
            "--input",
            &config_path.display().to_string(),
        ]));
        let Err(error) = lint_result else {
            return invalid_policy(
                "test.config_lint_stale_policy",
                "stale Tiger Style policy fields unexpectedly passed lint",
            );
        };
        let message = error.to_string();
        assert!(message.contains("stale Tiger Style policy field"));
        assert!(message.contains("max_error_findings"));
        Ok(())
    }

    #[test]
    fn config_lint_rejects_radar_artifact_kind_mismatch() -> Result<()> {
        let root = test_temp_path("remora-config-lint-mismatch-fixture");
        let _ = fs::remove_dir_all(&root);
        run_cli(&string_args(&[
            "radar-demo",
            "--output-dir",
            &root.display().to_string(),
            "--run",
        ]))?;

        let radar_config_path = root.join("configs/radar-correlate.json");
        let mut config: RadarCorrelateConfigFile = read_json_file(&radar_config_path)?;
        config.extraction_candidates_path = root
            .join("state/tigerstyle/tigerstyle-findings.json")
            .display()
            .to_string();
        write_json_file(&radar_config_path, &config)?;

        let report_path = root.join("config-lint-mismatch-report.json");
        let lint_result = run_cli(&string_args(&[
            "config",
            "lint",
            "--kind",
            "radar-correlate",
            "--input",
            &radar_config_path.display().to_string(),
            "--output",
            &report_path.display().to_string(),
        ]));
        let Err(error) = lint_result else {
            return invalid_policy(
                "test.config_lint_artifact_kind_mismatch",
                "mismatched radar artifact unexpectedly passed lint",
            );
        };
        let message = error.to_string();
        assert!(message.contains("artifact kind mismatch"));
        assert!(message.contains("remora.extraction-candidates.v1"));
        let report: ConfigLintReport = read_json_file(&report_path)?;
        assert_eq!(report.status, "error");
        assert_eq!(report.diagnostic_count, 1);
        let diagnostic =
            report
                .diagnostics
                .first()
                .ok_or_else(|| remora_core::Error::InvalidPolicy {
                    field: "test.config_lint_diagnostic",
                    reason: "expected structured diagnostic".to_owned(),
                })?;
        assert_eq!(diagnostic.code, "artifact_kind_mismatch");
        assert_eq!(
            diagnostic.field,
            "radar_correlation.extraction_candidates_path"
        );
        assert_eq!(
            diagnostic.artifact_role.as_deref(),
            Some("extraction_candidates")
        );
        let expected_path = root
            .join("state/tigerstyle/tigerstyle-findings.json")
            .display()
            .to_string();
        assert_eq!(diagnostic.path.as_deref(), Some(expected_path.as_str()));
        assert!(diagnostic.message.contains("artifact kind mismatch"));
        let sarif_output = run_cli(&string_args(&[
            "pipeline",
            "sarif",
            "--input",
            &report_path.display().to_string(),
        ]))?;
        let sarif: serde_json::Value = serde_json::from_str(&sarif_output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.config_lint_sarif",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(
            sarif.pointer("/runs/0/results/0/ruleId"),
            Some(&serde_json::json!("artifact_kind_mismatch"))
        );
        assert_eq!(
            sarif.pointer("/runs/0/results/0/level"),
            Some(&serde_json::json!("error"))
        );
        assert_eq!(
            sarif.pointer("/runs/0/results/0/properties/sourceCommand"),
            Some(&serde_json::json!("config lint"))
        );
        Ok(())
    }

    #[test]
    fn pipeline_sample_alias_writes_demo_fixture() -> Result<()> {
        let root = test_temp_path("remora-pipeline-sample-fixture");
        let _ = fs::remove_dir_all(&root);
        let output = run_cli(&string_args(&[
            "pipeline",
            "sample",
            "--output-dir",
            &root.display().to_string(),
        ]))?;
        let report: RadarDemoReport = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.pipeline_sample_report",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(report.command, "radar-demo");
        assert!(root.join("configs/radar-correlate.json").exists());
        Ok(())
    }

    #[test]
    fn tigerstyle_radar_sample_stdout_emits_valid_config() -> Result<()> {
        let root = test_temp_path("remora-tigerstyle-sample-root");
        let fixture_path = root.join("tigerstyle.ndjson");
        let output = run_cli(&string_args(&[
            "tigerstyle-radar",
            "sample",
            "--repository-root",
            &root.display().to_string(),
            "--fixture-path",
            &fixture_path.display().to_string(),
            "--profile",
            "boundary-first",
            "--max-error-findings",
            "1",
            "--max-warning-findings",
            "3",
            "--fail-on-tool-failure",
        ]))?;
        let config: TigerstyleRadarConfigFile = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.tigerstyle_sample_stdout",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(config.repository_root, root.display().to_string());
        assert_eq!(
            config.fixture_path,
            Some(fixture_path.display().to_string())
        );
        assert_eq!(
            config.policy,
            Some(TigerstyleThresholdPolicy {
                profile: TigerstyleRolloutProfile::BoundaryFirst,
                max_error_findings: 1,
                max_warning_findings: 3,
                fail_on_tool_failure: true,
            })
        );
        assert_eq!(
            config.command_args,
            Some(vec![
                "cargo".to_owned(),
                "tigerstyle".to_owned(),
                "check".to_owned(),
                "--output-format".to_owned(),
                "json".to_owned(),
            ])
        );
        Ok(())
    }

    #[test]
    fn tigerstyle_radar_sample_output_file_round_trips_into_tigerstyle_radar() -> Result<()> {
        let root = test_temp_path("remora-tigerstyle-sample-roundtrip-root");
        let state_dir = test_temp_path("remora-tigerstyle-sample-roundtrip-state");
        let config_path = test_temp_path("remora-tigerstyle-sample-config.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        fs::create_dir_all(root.join("src")).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.root",
                reason: error.to_string(),
            }
        })?;
        fs::write(root.join("src/lib.rs"), "pub fn value() -> u32 { 1 }\n").map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let fixture_path = root.join("tigerstyle.ndjson");
        fs::write(&fixture_path, tigerstyle_fixture_ndjson()).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.fixture",
                reason: error.to_string(),
            }
        })?;

        let sample_output = run_cli(&string_args(&[
            "tigerstyle-radar",
            "sample",
            "--repository-root",
            &root.display().to_string(),
            "--fixture-path",
            &fixture_path.display().to_string(),
            "--profile",
            "BoundaryFirst",
            "--max-error-findings",
            "1",
            "--max-warning-findings",
            "3",
            "--output",
            &config_path.display().to_string(),
        ]))?;
        let sample_report: TigerstyleRadarSampleReport = serde_json::from_str(&sample_output)
            .map_err(|error| remora_core::Error::InvalidPolicy {
                field: "test.tigerstyle_sample_report",
                reason: error.to_string(),
            })?;
        assert_eq!(sample_report.command, "tigerstyle-radar sample");
        assert_eq!(
            sample_report.output_path,
            Some(config_path.display().to_string())
        );
        assert!(config_path.is_file());

        let radar_output = run_cli(&string_args(&[
            "tigerstyle-radar",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let radar_report: TigerstyleRadarOrchestrationReport = serde_json::from_str(&radar_output)
            .map_err(|error| remora_core::Error::InvalidPolicy {
                field: "test.tigerstyle_radar_output",
                reason: error.to_string(),
            })?;
        assert_eq!(radar_report.command, "tigerstyle-radar");
        assert!(state_dir.join("tigerstyle-findings.json").is_file());

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    #[test]
    fn tigerstyle_radar_dry_run_writes_reasoning_report() -> Result<()> {
        let root = test_temp_path("remora-cli-tigerstyle-reasoning-root");
        let state_dir = test_temp_path("remora-cli-tigerstyle-reasoning-state");
        let config_path = test_temp_path("remora-cli-tigerstyle-reasoning-config.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        fs::create_dir_all(root.join("src")).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.root",
                reason: error.to_string(),
            }
        })?;
        fs::write(root.join("src/lib.rs"), "pub fn value() -> u32 { 1 }\n").map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let fixture_path = root.join("tigerstyle.ndjson");
        fs::write(&fixture_path, tigerstyle_fixture_ndjson()).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.fixture",
                reason: error.to_string(),
            }
        })?;
        let config = TigerstyleRadarConfigFile {
            repository_root: root.display().to_string(),
            fixture_path: Some(fixture_path.display().to_string()),
            command_args: None,
            tool_version: None,
            policy: Some(TigerstyleThresholdPolicy::smoke()),
            bounds: Some(TigerstyleRadarBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "tigerstyle-radar",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--reasoning-dry-run",
        ]))?;
        let report: TigerstyleRadarOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;

        assert_eq!(report.mode, "reasoning-dry-run");
        assert_eq!(report.stage_count, 6);
        assert!(
            state_dir
                .join("tigerstyle-reasoning-requests.json")
                .is_file()
        );
        assert!(state_dir.join("tigerstyle-reasoning-report.json").is_file());
        let requests: ReasoningRequestsArtifact =
            read_json_file(&state_dir.join("tigerstyle-reasoning-requests.json"))?;
        let reasoning_report: ReasoningStageReport =
            read_json_file(&state_dir.join("tigerstyle-reasoning-report.json"))?;
        assert_eq!(requests.request_count, 2);
        assert_eq!(reasoning_report.request_count, 2);
        assert!(requests.requests.iter().all(|request| {
            request.request.purpose == remora_core::HermesPurpose::ClassifyTigerstyleFinding
        }));
        assert!(
            reasoning_report
                .reports
                .iter()
                .all(|report| report.status.contains("was not invoked"))
        );
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    #[test]
    fn radar_correlate_writes_fixed_artifacts_and_preserves_inputs() -> Result<()> {
        let root = test_temp_path("remora-radar-correlate-root");
        let state_dir = test_temp_path("remora-radar-correlate-state");
        let config_path = test_temp_path("remora-radar-correlate-config.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        fs::create_dir_all(root.join("repo-a/src")).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.root",
                reason: error.to_string(),
            }
        })?;
        let source_path = root.join("repo-a/src/lib.rs");
        fs::write(&source_path, "pub fn value() -> u32 { 1 }\n").map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        fs::write(&extraction_path, to_json(&radar_extraction_artifact())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.extraction_artifact",
                reason: error.to_string(),
            }
        })?;
        fs::write(&tiger_path, to_json(&radar_tigerstyle_artifact())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.tigerstyle_artifact",
                reason: error.to_string(),
            }
        })?;
        let before_source = fs::read_to_string(&source_path).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.source",
                reason: error.to_string(),
            }
        })?;
        let before_extraction = fs::read_to_string(&extraction_path).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.extraction_artifact",
                reason: error.to_string(),
            }
        })?;
        let before_tiger = fs::read_to_string(&tiger_path).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.tigerstyle_artifact",
                reason: error.to_string(),
            }
        })?;
        let config = RadarCorrelateConfigFile {
            extraction_candidates_path: extraction_path.display().to_string(),
            tigerstyle_findings: vec![RadarCorrelateTigerstyleSourceConfig {
                repository_id: "repo-a".to_owned(),
                path: tiger_path.display().to_string(),
            }],
            external_analysis: Vec::new(),
            external_analysis_bounds: None,
            policy: None,
            bounds: Some(RadarCorrelationBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
            max_artifact_bytes: Some(1024 * 1024),
            max_dashboard_candidate_ids: Some(8),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "radar-correlate",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let report: RadarCorrelationOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;

        assert_eq!(report.command, "radar-correlate");
        assert_eq!(report.mode, "report-only");
        assert_eq!(report.stage_count, 5);
        assert!(state_dir.join("radar-correlation-input.json").is_file());
        assert!(state_dir.join("radar-correlation-overlaps.json").is_file());
        assert!(state_dir.join("radar-correlation-report.json").is_file());
        assert!(state_dir.join("radar-correlation-dashboard.json").is_file());
        assert!(
            state_dir
                .join("radar-correlation-reasoning-requests.json")
                .is_file()
        );
        assert!(
            !state_dir
                .join("radar-correlation-reasoning-report.json")
                .exists()
        );
        assert_eq!(
            before_source,
            fs::read_to_string(&source_path).unwrap_or_default()
        );
        assert_eq!(
            before_extraction,
            fs::read_to_string(&extraction_path).unwrap_or_default()
        );
        assert_eq!(
            before_tiger,
            fs::read_to_string(&tiger_path).unwrap_or_default()
        );
        let overlaps: RadarCorrelationOverlapsArtifact =
            read_json_file(&state_dir.join("radar-correlation-overlaps.json"))?;
        let dashboard: remora_core::RadarCorrelationDashboard =
            read_json_file(&state_dir.join("radar-correlation-dashboard.json"))?;
        assert_eq!(overlaps.overlap_count, 1);
        assert_eq!(dashboard.overlap_count, 1);
        assert_eq!(dashboard.top_candidate_ids, vec!["cluster-a".to_owned()]);
        assert!(!root.join("radar-correlation-report.json").exists());
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    #[test]
    fn radar_correlate_sample_stdout_emits_valid_config() -> Result<()> {
        let output = run_cli(&string_args(&[
            "radar-correlate",
            "sample",
            "--extraction-candidates",
            "/tmp/extraction-candidates.json",
            "--tigerstyle-findings",
            "/tmp/tigerstyle-findings.json",
            "--tigerstyle-repository-id",
            "repo-a",
            "--external-analysis",
            "/tmp/external-analysis-report.json",
        ]))?;
        let config: RadarCorrelateConfigFile = serde_json::from_str(&output).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.output",
                reason: error.to_string(),
            }
        })?;
        assert_eq!(
            config.extraction_candidates_path,
            "/tmp/extraction-candidates.json"
        );
        assert_eq!(config.tigerstyle_findings.len(), 1);
        assert_eq!(config.external_analysis.len(), 1);
        assert_eq!(config.max_dashboard_candidate_ids, Some(8));
        let artifacts_config = radar_correlation_artifacts_config(config)?;
        artifacts_config.bounds.validate()?;
        artifacts_config.external_analysis_bounds.validate()?;
        Ok(())
    }

    #[test]
    fn radar_correlate_sample_output_config_is_accepted() -> Result<()> {
        let root = test_temp_path("remora-radar-correlate-sample-root");
        let state_dir = test_temp_path("remora-radar-correlate-sample-state");
        let config_path = test_temp_path("remora-radar-correlate-sample.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test.root",
            reason: error.to_string(),
        })?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        fs::write(&extraction_path, to_json(&radar_extraction_artifact())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.extraction_artifact",
                reason: error.to_string(),
            }
        })?;
        fs::write(&tiger_path, to_json(&radar_tigerstyle_artifact())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.tigerstyle_artifact",
                reason: error.to_string(),
            }
        })?;

        let sample_output = run_cli(&string_args(&[
            "radar-correlate",
            "sample",
            "--extraction-candidates",
            &extraction_path.display().to_string(),
            "--tigerstyle-findings",
            &tiger_path.display().to_string(),
            "--tigerstyle-repository-id",
            "repo-a",
            "--output",
            &config_path.display().to_string(),
        ]))?;
        let sample_report: RadarCorrelateSampleReport = serde_json::from_str(&sample_output)
            .map_err(|error| remora_core::Error::InvalidPolicy {
                field: "test.sample_output",
                reason: error.to_string(),
            })?;
        assert_eq!(sample_report.command, "radar-correlate sample");
        assert!(config_path.is_file());

        let output = run_cli(&string_args(&[
            "radar-correlate",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
        ]))?;
        let report: RadarCorrelationOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;
        assert_eq!(report.command, "radar-correlate");
        assert_eq!(report.mode, "report-only");
        assert!(state_dir.join("radar-correlation-report.json").is_file());
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    #[test]
    fn radar_correlate_writes_reasoning_dry_run_artifacts() -> Result<()> {
        let root = test_temp_path("remora-radar-correlate-reasoning-root");
        let state_dir = test_temp_path("remora-radar-correlate-reasoning-state");
        let config_path = test_temp_path("remora-radar-correlate-reasoning.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test.root",
            reason: error.to_string(),
        })?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        fs::write(&extraction_path, to_json(&radar_extraction_artifact())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.extraction_artifact",
                reason: error.to_string(),
            }
        })?;
        fs::write(&tiger_path, to_json(&radar_tigerstyle_artifact())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.tigerstyle_artifact",
                reason: error.to_string(),
            }
        })?;
        let config = RadarCorrelateConfigFile {
            extraction_candidates_path: extraction_path.display().to_string(),
            tigerstyle_findings: vec![RadarCorrelateTigerstyleSourceConfig {
                repository_id: "repo-a".to_owned(),
                path: tiger_path.display().to_string(),
            }],
            external_analysis: Vec::new(),
            external_analysis_bounds: None,
            policy: None,
            bounds: Some(RadarCorrelationBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
            max_artifact_bytes: Some(1024 * 1024),
            max_dashboard_candidate_ids: Some(8),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let output = run_cli(&string_args(&[
            "radar-correlate",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--reasoning-dry-run",
        ]))?;
        let report: RadarCorrelationOrchestrationReport =
            serde_json::from_str(&output).map_err(|error| {
                remora_core::Error::InvalidPolicy {
                    field: "test.output",
                    reason: error.to_string(),
                }
            })?;

        assert_eq!(report.mode, "reasoning-dry-run");
        assert_eq!(report.stage_count, 6);
        let requests: ReasoningRequestsArtifact =
            read_json_file(&state_dir.join("radar-correlation-reasoning-requests.json"))?;
        let reasoning_report: ReasoningStageReport =
            read_json_file(&state_dir.join("radar-correlation-reasoning-report.json"))?;
        assert_eq!(requests.request_count, 1);
        assert_eq!(reasoning_report.request_count, 1);
        assert!(requests.requests.iter().all(|request| {
            request.request.purpose
                == remora_core::HermesPurpose::ClassifyRadarCorrelationCandidate
        }));
        assert!(reasoning_report.reports.iter().all(|report| {
            report.status.contains("was not invoked") && report.typed_response.is_none()
        }));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    #[test]
    fn radar_correlate_provider_failure_preserves_deterministic_artifacts() -> Result<()> {
        let root = test_temp_path("remora-radar-correlate-failure-root");
        let state_dir = test_temp_path("remora-radar-correlate-failure-state");
        let config_path = test_temp_path("remora-radar-correlate-failure.json");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        fs::create_dir_all(&root).map_err(|error| remora_core::Error::InvalidPolicy {
            field: "test.root",
            reason: error.to_string(),
        })?;
        let extraction_path = root.join("extraction-candidates.json");
        let tiger_path = root.join("tigerstyle-findings.json");
        fs::write(&extraction_path, to_json(&radar_extraction_artifact())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.extraction_artifact",
                reason: error.to_string(),
            }
        })?;
        fs::write(&tiger_path, to_json(&radar_tigerstyle_artifact())?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.tigerstyle_artifact",
                reason: error.to_string(),
            }
        })?;
        let config = RadarCorrelateConfigFile {
            extraction_candidates_path: extraction_path.display().to_string(),
            tigerstyle_findings: vec![RadarCorrelateTigerstyleSourceConfig {
                repository_id: "repo-a".to_owned(),
                path: tiger_path.display().to_string(),
            }],
            external_analysis: Vec::new(),
            external_analysis_bounds: None,
            policy: None,
            bounds: Some(RadarCorrelationBounds::conservative_default()),
            reasoning_bounds: Some(RunBounds::conservative_default()),
            max_artifact_bytes: Some(1024 * 1024),
            max_dashboard_candidate_ids: Some(8),
        };
        fs::write(&config_path, to_json(&config)?).map_err(|error| {
            remora_core::Error::InvalidPolicy {
                field: "test.config",
                reason: error.to_string(),
            }
        })?;

        let result = run_cli(&string_args(&[
            "radar-correlate",
            "--config",
            &config_path.display().to_string(),
            "--state-dir",
            &state_dir.display().to_string(),
            "--reasoning-execute",
            "--binary",
            "/definitely/missing/remora-hermes",
        ]));

        assert!(result.is_err());
        assert!(state_dir.join("radar-correlation-report.json").is_file());
        assert!(state_dir.join("radar-correlation-dashboard.json").is_file());
        assert!(
            state_dir
                .join("radar-correlation-reasoning-requests.json")
                .is_file()
        );
        let reasoning_report_path = state_dir.join("radar-correlation-reasoning-report.json");
        assert!(reasoning_report_path.is_file());
        let reasoning_report: ReasoningStageReport = read_json_file(&reasoning_report_path)?;
        assert!(!reasoning_report.reports.is_empty());
        let attempts: Vec<_> = reasoning_report
            .reports
            .iter()
            .flat_map(|report| report.attempts.iter())
            .collect();
        assert!(
            reasoning_report
                .reports
                .iter()
                .all(|report| report.status.starts_with("failed: "))
        );
        assert!(!attempts.is_empty());
        assert!(
            attempts
                .iter()
                .all(|attempt| attempt.failure_code.as_deref() == Some("spawn_failed"))
        );
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_file(&config_path);
        Ok(())
    }

    fn radar_extraction_artifact() -> serde_json::Value {
        serde_json::json!({
            "schema_version": "remora.extraction-candidates.v1",
            "command": "extraction-radar",
            "candidate_count": 1,
            "excluded_count": 0,
            "candidates": [radar_candidate()],
            "excluded_candidates": []
        })
    }

    fn radar_tigerstyle_artifact() -> serde_json::Value {
        serde_json::json!({
            "schema_version": "remora.tigerstyle-findings.v1",
            "command": "tigerstyle-radar",
            "finding_count": 1,
            "findings": [radar_finding()]
        })
    }

    fn radar_candidate() -> ExtractionCandidate {
        ExtractionCandidate {
            cluster_id: "cluster-a".to_owned(),
            regions: vec![remora_core::ExtractionRegion {
                repository_id: "repo-a".to_owned(),
                file_path: "src/lib.rs".to_owned(),
                language: "rust".to_owned(),
                start_line: 1,
                end_line: 8,
                line_count: 8,
                token_count: 64,
                selected_text_digest: "sha256:radar-a".to_owned(),
            }],
            duplicated_lines: 16,
            duplicated_tokens: 128,
            similarity_ppm: 940_000,
            classification: remora_core::ExtractionClassification::SharedLibraryCandidate,
            exclusion_reason: None,
            rank_score: 4_000,
        }
    }

    fn radar_finding() -> TigerstyleFinding {
        TigerstyleFinding {
            finding_id: "finding-a".to_owned(),
            lint: "no_unwrap".to_owned(),
            group: remora_core::TigerstyleGroup::Safety,
            severity: remora_core::TigerstyleSeverity::Error,
            file_path: "src/lib.rs".to_owned(),
            line: 4,
            column: 1,
            message: "avoid unwrap".to_owned(),
            suggestion: Some("use ?".to_owned()),
            fixability: remora_core::TigerstyleFixability::MachineApplicable,
            principle: "Handle All Errors".to_owned(),
            crate_name: "remora".to_owned(),
            rank_score: 1_200,
        }
    }

    fn tigerstyle_fixture_ndjson() -> &'static str {
        r#"{"version":1,"index":"F1","lint":"no_unwrap","group":"tigerstyle::safety","severity":"error","file":"src/lib.rs","line":1,"column":1,"message":"avoid unwrap","suggestion":"use ?","applicability":"MaybeIncorrect","principle":"Handle All Errors","crate_name":"remora"}
{"version":1,"index":"F2","lint":"compound_assertion","group":"tigerstyle::safety","severity":"warning","file":"src/lib.rs","line":2,"column":1,"message":"split assertion","suggestion":"assert!(a);","applicability":"MachineApplicable","principle":"Assertion Density","crate_name":"remora"}
"#
    }
