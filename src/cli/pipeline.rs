fn pipeline_run_stage_report(
    kind: ConfigLintKind,
    config_path: &Path,
    state_dir: &Path,
    status: &str,
    report_path: Option<PathBuf>,
    diagnostics: Vec<ConfigLintDiagnostic>,
) -> PipelineRunStageReport {
    PipelineRunStageReport {
        kind: kind.as_str().to_owned(),
        config_path: config_path.display().to_string(),
        state_dir: state_dir.display().to_string(),
        status: status.to_owned(),
        report_path: report_path.map(|path| path.display().to_string()),
        diagnostic_count: bounded_u32(diagnostics.len()).unwrap_or(u32::MAX),
        diagnostics,
    }
}

fn write_pipeline_run_junit_file(path: &Path, report: &PipelineRunReport) -> Result<()> {
    let content = pipeline_run_junit_xml(report);
    write_bounded_text_file(path, "junit_output_file", &content)
}

fn pipeline_run_junit_xml(report: &PipelineRunReport) -> String {
    let tests = report.stages.len();
    let skipped = report
        .stages
        .iter()
        .filter(|stage| stage.status == "skipped")
        .count();
    let failures = report
        .stages
        .iter()
        .filter(|stage| stage.status != "ok" && stage.status != "skipped")
        .count();
    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str(&format!(
        "<testsuite name=\"changebot.pipeline.run\" tests=\"{}\" failures=\"{}\" skipped=\"{}\" errors=\"0\">\n",
        tests, failures, skipped
    ));
    xml.push_str("  <properties>\n");
    xml.push_str(&format!(
        "    <property name=\"command\" value=\"{}\"/>\n",
        xml_escape_attr(&report.command)
    ));
    xml.push_str(&format!(
        "    <property name=\"status\" value=\"{}\"/>\n",
        xml_escape_attr(&report.status)
    ));
    xml.push_str(&format!(
        "    <property name=\"manifest_path\" value=\"{}\"/>\n",
        xml_escape_attr(&report.manifest_path)
    ));
    xml.push_str(&format!(
        "    <property name=\"diagnostic_count\" value=\"{}\"/>\n",
        report.diagnostic_count
    ));
    xml.push_str("  </properties>\n");
    for stage in &report.stages {
        xml.push_str(&format!(
            "  <testcase classname=\"changebot.pipeline\" name=\"{}\" file=\"{}\">\n",
            xml_escape_attr(&stage.kind),
            xml_escape_attr(&stage.config_path)
        ));
        if stage.status == "skipped" {
            xml.push_str(&format!(
                "    <skipped message=\"{}\"/>\n",
                xml_escape_attr("stage skipped by explicit resume")
            ));
        } else if stage.status != "ok" {
            xml.push_str(&format!(
                "    <failure message=\"{}\">{}</failure>\n",
                xml_escape_attr(&stage.status),
                xml_escape_text(&pipeline_run_stage_failure_text(stage))
            ));
        }
        if let Some(report_path) = &stage.report_path {
            xml.push_str(&format!(
                "    <system-out>{}</system-out>\n",
                xml_escape_text(report_path)
            ));
        }
        xml.push_str("  </testcase>\n");
    }
    xml.push_str("</testsuite>\n");
    xml
}

fn pipeline_run_stage_failure_text(stage: &PipelineRunStageReport) -> String {
    if stage.diagnostics.is_empty() {
        return format!("stage {} finished with status {}", stage.kind, stage.status);
    }
    stage
        .diagnostics
        .iter()
        .map(|diagnostic| {
            format!(
                "{}:{}:{}:{}",
                diagnostic.severity, diagnostic.field, diagnostic.code, diagnostic.message
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn xml_escape_attr(value: &str) -> String {
    xml_escape(value)
}

fn xml_escape_text(value: &str) -> String {
    xml_escape(value)
}

fn xml_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '\"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

fn pipeline_run_stage_state_dir(state_root: &Path, kind: ConfigLintKind) -> PathBuf {
    match kind {
        ConfigLintKind::ExtractionRadar => state_root.join("extraction"),
        ConfigLintKind::TigerstyleRadar => state_root.join("tigerstyle"),
        ConfigLintKind::ExternalAnalysis => state_root.join("external"),
        ConfigLintKind::RadarCorrelate => state_root.join("radar"),
        ConfigLintKind::ReviewSchedule => state_root.join("review-schedule"),
        ConfigLintKind::ForgeProvider => state_root.join("forge-provider"),
    }
}

fn pipeline_run_stage_report_path(state_dir: &Path, kind: ConfigLintKind) -> PathBuf {
    match kind {
        ConfigLintKind::ExtractionRadar => state_dir.join("extraction-report.json"),
        ConfigLintKind::TigerstyleRadar => state_dir.join("tigerstyle-report.json"),
        ConfigLintKind::ExternalAnalysis => state_dir.join("external-analysis-report.json"),
        ConfigLintKind::RadarCorrelate => state_dir.join("radar-correlation-report.json"),
        ConfigLintKind::ReviewSchedule => state_dir.join("review-schedule-report.json"),
        ConfigLintKind::ForgeProvider => state_dir.join("forge-provider-report.json"),
    }
}

fn resume_stage_report_is_valid(
    kind: ConfigLintKind,
    config_path: &Path,
    _state_dir: &Path,
    report_path: &Path,
) -> bool {
    if !report_path.is_file() || !resume_stage_report_has_expected_schema(kind, report_path) {
        return false;
    }
    let Ok(report_timestamp) = fs::metadata(report_path).and_then(|metadata| metadata.modified())
    else {
        return false;
    };
    let Some(newest_dependency_timestamp) = newest_resume_dependency_timestamp(kind, config_path)
    else {
        return false;
    };
    report_timestamp >= newest_dependency_timestamp
}

fn newest_resume_dependency_timestamp(
    kind: ConfigLintKind,
    config_path: &Path,
) -> Option<SystemTime> {
    let mut newest = newest_modified_time_for_path(config_path)?;
    for dependency_path in resume_stage_dependency_paths(kind, config_path)? {
        newest = newest.max(newest_modified_time_for_path(&dependency_path)?);
    }
    Some(newest)
}

fn newest_modified_time_for_path(path: &Path) -> Option<SystemTime> {
    let metadata = fs::metadata(path).ok()?;
    if metadata.is_file() {
        return metadata.modified().ok();
    }
    if !metadata.is_dir() {
        return None;
    }
    let mut newest = metadata.modified().ok()?;
    let mut stack = vec![path.to_path_buf()];
    let mut visited = 0usize;
    while let Some(current) = stack.pop() {
        visited = visited.checked_add(1)?;
        if visited > MAX_PIPELINE_RESUME_DEPENDENCY_ENTRIES {
            return None;
        }
        let entries = fs::read_dir(&current).ok()?;
        for entry in entries {
            let entry = entry.ok()?;
            let entry_metadata = entry.metadata().ok()?;
            newest = newest.max(entry_metadata.modified().ok()?);
            if entry_metadata.is_dir() {
                stack.push(entry.path());
            }
        }
    }
    Some(newest)
}

fn resume_stage_dependency_paths(kind: ConfigLintKind, config_path: &Path) -> Option<Vec<PathBuf>> {
    match kind {
        ConfigLintKind::ExtractionRadar => {
            let config: ExtractionRadarConfigFile = read_json_file(config_path).ok()?;
            Some(vec![PathBuf::from(config.scanner_output_path)])
        }
        ConfigLintKind::TigerstyleRadar => {
            let config: TigerstyleRadarConfigFile = read_json_file(config_path).ok()?;
            let mut paths = vec![PathBuf::from(config.repository_root)];
            if let Some(fixture_path) = config.fixture_path {
                paths.push(PathBuf::from(fixture_path));
            }
            Some(paths)
        }
        ConfigLintKind::ExternalAnalysis => {
            let config: ExternalAnalysisConfigFile = read_json_file(config_path).ok()?;
            Some(
                config
                    .artifact_paths
                    .into_iter()
                    .map(PathBuf::from)
                    .collect(),
            )
        }
        ConfigLintKind::RadarCorrelate => {
            let config: RadarCorrelateConfigFile = read_json_file(config_path).ok()?;
            let mut paths = vec![PathBuf::from(config.extraction_candidates_path)];
            paths.extend(
                config
                    .tigerstyle_findings
                    .into_iter()
                    .map(|source| PathBuf::from(source.path)),
            );
            paths.extend(
                config
                    .external_analysis
                    .into_iter()
                    .map(|source| PathBuf::from(source.path)),
            );
            Some(paths)
        }
        ConfigLintKind::ReviewSchedule => Some(vec![config_path.to_path_buf()]),
        ConfigLintKind::ForgeProvider => Some(vec![config_path.to_path_buf()]),
    }
}

fn resume_stage_report_has_expected_schema(kind: ConfigLintKind, report_path: &Path) -> bool {
    let Ok(report): std::result::Result<serde_json::Value, _> = read_json_file(report_path) else {
        return false;
    };
    match kind {
        ConfigLintKind::ExtractionRadar => {
            report
                .get("candidates")
                .and_then(|value| value.as_array())
                .is_some()
                && report
                    .get("summary")
                    .and_then(|value| value.as_object())
                    .is_some()
        }
        ConfigLintKind::TigerstyleRadar => {
            report
                .get("runner")
                .and_then(|value| value.as_object())
                .is_some()
                && report
                    .get("policy")
                    .and_then(|value| value.as_object())
                    .is_some()
                && report
                    .get("findings")
                    .and_then(|value| value.as_array())
                    .is_some()
        }
        ConfigLintKind::ExternalAnalysis => {
            report.get("command").and_then(|value| value.as_str()) == Some("external-analysis")
                && report
                    .get("accepted_count")
                    .and_then(|value| value.as_u64())
                    .is_some()
                && report
                    .get("source_artifact_refs")
                    .and_then(|value| value.as_array())
                    .is_some()
        }
        ConfigLintKind::RadarCorrelate => {
            report
                .get("input")
                .and_then(|value| value.as_object())
                .is_some()
                && report
                    .get("report")
                    .and_then(|value| value.as_object())
                    .is_some()
                && report
                    .get("dashboard")
                    .and_then(|value| value.as_object())
                    .is_some()
        }
        ConfigLintKind::ReviewSchedule => {
            report.get("command").and_then(|value| value.as_str()) == Some("review-schedule")
        }
        ConfigLintKind::ForgeProvider => {
            report.get("command").and_then(|value| value.as_str()) == Some("config lint")
                && report.get("kind").and_then(|value| value.as_str()) == Some("forge-provider")
        }
    }
}

fn run_pipeline_stage(
    kind: ConfigLintKind,
    config_path: &Path,
    state_dir: &Path,
) -> Result<PathBuf> {
    let report_path = pipeline_run_stage_report_path(state_dir, kind);
    if kind == ConfigLintKind::ForgeProvider {
        let args = vec![
            "config".to_owned(),
            "lint".to_owned(),
            "--kind".to_owned(),
            kind.as_str().to_owned(),
            "--input".to_owned(),
            config_path.display().to_string(),
            "--output".to_owned(),
            report_path.display().to_string(),
        ];
        let _output = run_cli(&args)?;
        return Ok(report_path);
    }

    let mut args = vec![
        kind.as_str().to_owned(),
        "--config".to_owned(),
        config_path.display().to_string(),
        "--state-dir".to_owned(),
        state_dir.display().to_string(),
    ];
    if matches!(
        kind,
        ConfigLintKind::ExtractionRadar
            | ConfigLintKind::TigerstyleRadar
            | ConfigLintKind::RadarCorrelate
    ) {
        args.push("--hermes-dry-run".to_owned());
    }
    let _output = run_cli(&args)?;
    Ok(report_path)
}

fn pipeline_lint_report_from_manifest(
    manifest_path: &Path,
) -> std::result::Result<PipelineLintReport, Box<(changebot_core::Error, Option<PipelineLintReport>)>>
{
    let manifest: PipelineLintManifest =
        read_json_file(manifest_path).map_err(|error| Box::new((error, None)))?;
    let ordered_exports = validate_pipeline_lint_manifest(&manifest).map_err(|error| {
        let diagnostic = config_lint_diagnostic_from_error(&error);
        let report = pipeline_lint_report(manifest_path, "error", Vec::new(), vec![diagnostic]);
        Box::new((error, Some(report)))
    })?;

    let mut stages = Vec::new();
    for (kind, path) in ordered_exports {
        match config_lint_report_for_file(kind, None, &path) {
            Ok(stage_report) => stages.push(stage_report),
            Err(boxed) => {
                let (error, stage_report) = *boxed;
                stages.push(stage_report);
                let diagnostics = stages
                    .iter()
                    .flat_map(|stage| stage.diagnostics.iter().cloned())
                    .collect();
                let report = pipeline_lint_report(manifest_path, "error", stages, diagnostics);
                return Err(Box::new((error, Some(report))));
            }
        }
    }

    Ok(pipeline_lint_report(
        manifest_path,
        "ok",
        stages,
        Vec::new(),
    ))
}

fn pipeline_lint_report(
    manifest_path: &Path,
    status: &str,
    stages: Vec<ConfigLintReport>,
    diagnostics: Vec<ConfigLintDiagnostic>,
) -> PipelineLintReport {
    PipelineLintReport {
        command: "pipeline lint".to_owned(),
        mode: "read-only".to_owned(),
        manifest_path: manifest_path.display().to_string(),
        status: status.to_owned(),
        stage_count: bounded_u32(stages.len()).unwrap_or(u32::MAX),
        diagnostic_count: bounded_u32(diagnostics.len()).unwrap_or(u32::MAX),
        stages,
        diagnostics,
    }
}

fn validate_pipeline_lint_manifest(
    manifest: &PipelineLintManifest,
) -> Result<Vec<(ConfigLintKind, PathBuf)>> {
    if manifest.schema_version != "changebot.nickel-pipeline.v1" {
        return invalid_policy(
            "pipeline_lint.schema_version",
            format!(
                "unsupported pipeline manifest schema `{}`",
                manifest.schema_version
            ),
        );
    }
    if manifest.lint_order.is_empty() {
        return invalid_policy("pipeline_lint.lint_order", "lint order must not be empty");
    }
    if manifest.lint_order.len() > 8 {
        return invalid_policy("pipeline_lint.lint_order", "lint order exceeds 8 stages");
    }
    if manifest.config_exports.len() > 8 {
        return invalid_policy(
            "pipeline_lint.config_exports",
            "config exports exceed 8 stages",
        );
    }

    let mut seen_exports = BTreeSet::new();
    for export in &manifest.config_exports {
        let kind = parse_config_lint_kind(&export.kind)?;
        if !seen_exports.insert(export.kind.as_str()) {
            return invalid_policy(
                "pipeline_lint.config_exports.kind",
                format!("duplicate pipeline export kind `{}`", export.kind),
            );
        }
        if export.field != kind.nickel_field() {
            return invalid_policy(
                "pipeline_lint.config_exports.field",
                format!(
                    "pipeline export kind `{}` must use field `{}`",
                    kind.as_str(),
                    kind.nickel_field()
                ),
            );
        }
        if export.path.is_empty() {
            return invalid_policy(
                "pipeline_lint.config_exports.path",
                format!("pipeline export kind `{}` has empty path", kind.as_str()),
            );
        }
    }

    let mut seen_order = BTreeSet::new();
    let mut ordered = Vec::new();
    for kind_name in &manifest.lint_order {
        let kind = parse_config_lint_kind(kind_name)?;
        if !seen_order.insert(kind_name.as_str()) {
            return invalid_policy(
                "pipeline_lint.lint_order.kind",
                format!("duplicate pipeline lint order kind `{kind_name}`"),
            );
        }
        let export = manifest
            .config_exports
            .iter()
            .find(|export| export.kind == *kind_name)
            .ok_or_else(|| changebot_core::Error::InvalidPolicy {
                field: "pipeline_lint.lint_order",
                reason: format!("missing pipeline export for ordered kind `{kind_name}`"),
            })?;
        ordered.push((kind, PathBuf::from(&export.path)));
    }

    if seen_exports != seen_order {
        return invalid_policy(
            "pipeline_lint.config_exports",
            "pipeline config exports must match lint order kinds exactly",
        );
    }

    Ok(ordered)
}

fn run_radar_demo(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let output_dir = require_path(&options, "--output-dir")?;
    fs::create_dir_all(&output_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "radar_demo.output_dir",
        reason: error.to_string(),
    })?;

    let external_source = RadarDemoExternalSource::from_options(&options)?;
    let fixture_dir = output_dir.join("fixtures");
    let config_dir = output_dir.join("configs");
    let state_dir = output_dir.join("state");
    let repo_dir = fixture_dir.join("repo-a");
    let repo_src_dir = repo_dir.join("src");
    fs::create_dir_all(&repo_src_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "radar_demo.repo_dir",
        reason: error.to_string(),
    })?;
    fs::create_dir_all(&config_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "radar_demo.config_dir",
        reason: error.to_string(),
    })?;
    fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "radar_demo.state_dir",
        reason: error.to_string(),
    })?;

    let repo_file = repo_src_dir.join("lib.rs");
    let scanner_path = fixture_dir.join("extraction-scanner.json");
    let tigerstyle_fixture_path = fixture_dir.join("tigerstyle.ndjson");
    let external_artifact_path = fixture_dir.join("external-analysis-artifact.json");
    let vericoder_trajectory_path = fixture_dir.join("vericoder-trajectory-record.json");
    let vericoder_wrap_report_path = state_dir
        .join("external")
        .join("vericoder-wrap-report.json");
    let extraction_config_path = config_dir.join("extraction-radar.json");
    let tigerstyle_config_path = config_dir.join("tigerstyle-radar.json");
    let external_config_path = config_dir.join("external-analysis.json");
    let radar_config_path = config_dir.join("radar-correlate.json");

    write_bounded_text_file(
        &repo_file,
        "radar_demo.repo_file",
        &radar_demo_source_file(),
    )?;
    write_json_file(&scanner_path, &radar_demo_scanner_json())?;
    write_bounded_text_file(
        &tigerstyle_fixture_path,
        "radar_demo.tigerstyle_fixture",
        radar_demo_tigerstyle_ndjson(),
    )?;
    match external_source {
        RadarDemoExternalSource::Normalized => {
            write_json_file(
                &external_artifact_path,
                &radar_demo_external_analysis_json(),
            )?;
        }
        RadarDemoExternalSource::VericoderWrapper => {
            write_json_file(
                &vericoder_trajectory_path,
                &radar_demo_vericoder_trajectory_json(),
            )?;
        }
    }

    let extraction_config = ExtractionRadarConfigFile {
        scanner_output_path: scanner_path.display().to_string(),
        bounds: Some(ExtractionRadarBounds::conservative_default()),
        reasoning_bounds: Some(RunBounds::conservative_default()),
    };
    let tigerstyle_config = TigerstyleRadarConfigFile {
        repository_root: repo_dir.display().to_string(),
        fixture_path: Some(tigerstyle_fixture_path.display().to_string()),
        command_args: Some(vec![
            "cargo".to_owned(),
            "tigerstyle".to_owned(),
            "check".to_owned(),
            "--output-format".to_owned(),
            "json".to_owned(),
        ]),
        tool_version: Some("demo-fixture".to_owned()),
        policy: Some(TigerstyleThresholdPolicy {
            profile: TigerstyleRolloutProfile::BoundaryFirst,
            max_error_findings: 1,
            max_warning_findings: 3,
            fail_on_tool_failure: true,
        }),
        bounds: Some(TigerstyleRadarBounds::conservative_default()),
        reasoning_bounds: Some(RunBounds::conservative_default()),
    };
    let external_config = ExternalAnalysisConfigFile {
        artifact_paths: vec![external_artifact_path.display().to_string()],
        adapters: vec![ExternalAnalysisAdapterDescriptor {
            adapter_id: "vericoder-trajectory".to_owned(),
            tool_kind: changebot_core::ExternalAnalysisToolKind::VericoderMvp,
            artifact_kinds: vec!["vericoder.trajectory-record.v1".to_owned()],
            capabilities: vec![
                changebot_core::ExternalAnalysisCapability::ReadOnlyAnalysis,
                changebot_core::ExternalAnalysisCapability::ProofChecking,
            ],
            advisory_label: Some("advisory-report-only".to_owned()),
        }],
        bounds: Some(ExternalAnalysisBounds::conservative_default()),
        max_artifact_bytes: Some(65_536),
    };
    let radar_config = RadarCorrelateConfigFile {
        extraction_candidates_path: state_dir
            .join("extraction")
            .join("extraction-candidates.json")
            .display()
            .to_string(),
        tigerstyle_findings: vec![RadarCorrelateTigerstyleSourceConfig {
            repository_id: "repo-a".to_owned(),
            path: state_dir
                .join("tigerstyle")
                .join("tigerstyle-findings.json")
                .display()
                .to_string(),
        }],
        external_analysis: vec![RadarCorrelateExternalAnalysisSourceConfig {
            path: state_dir
                .join("external")
                .join("external-analysis-report.json")
                .display()
                .to_string(),
        }],
        external_analysis_bounds: Some(ExternalAnalysisBounds::conservative_default()),
        policy: Some(RadarCorrelationPolicy::conservative_default()),
        bounds: Some(RadarCorrelationBounds::conservative_default()),
        reasoning_bounds: Some(RunBounds::conservative_default()),
        max_artifact_bytes: Some(1024 * 1024),
        max_dashboard_candidate_ids: Some(8),
    };

    write_json_file(&extraction_config_path, &extraction_config)?;
    write_json_file(&tigerstyle_config_path, &tigerstyle_config)?;
    write_json_file(&external_config_path, &external_config)?;
    write_json_file(&radar_config_path, &radar_config)?;

    let pipeline_paths = RadarDemoPipelinePaths {
        extraction_config_path: &extraction_config_path,
        tigerstyle_config_path: &tigerstyle_config_path,
        external_config_path: &external_config_path,
        radar_config_path: &radar_config_path,
        state_dir: &state_dir,
        vericoder_trajectory_path: &vericoder_trajectory_path,
        external_artifact_path: &external_artifact_path,
        vericoder_wrap_report_path: &vericoder_wrap_report_path,
    };
    let run_commands = radar_demo_run_commands(&pipeline_paths, external_source);
    let readme_path = output_dir.join("README.md");
    write_bounded_text_file(
        &readme_path,
        "radar_demo.readme",
        &radar_demo_readme(&run_commands),
    )?;

    let run_reports = if options.has_flag("--run") {
        run_radar_demo_pipeline(&pipeline_paths, external_source)?
    } else {
        Vec::new()
    };
    let mode = if run_reports.is_empty() {
        "write"
    } else {
        "run"
    };

    let report = RadarDemoReport {
        command: "radar-demo".to_owned(),
        mode: mode.to_owned(),
        output_dir: output_dir.display().to_string(),
        external_source: external_source.as_str().to_owned(),
        fixture_paths: radar_demo_fixture_paths(
            &repo_file,
            &scanner_path,
            &tigerstyle_fixture_path,
            &external_artifact_path,
            &vericoder_trajectory_path,
            external_source,
        ),
        config_paths: vec![
            extraction_config_path.display().to_string(),
            tigerstyle_config_path.display().to_string(),
            external_config_path.display().to_string(),
            radar_config_path.display().to_string(),
            readme_path.display().to_string(),
        ],
        state_dirs: vec![
            state_dir.join("extraction").display().to_string(),
            state_dir.join("tigerstyle").display().to_string(),
            state_dir.join("external").display().to_string(),
            state_dir.join("radar").display().to_string(),
        ],
        run_commands,
        run_reports,
    };
    to_json(&report)
}

fn run_radar_demo_pipeline(
    paths: &RadarDemoPipelinePaths<'_>,
    external_source: RadarDemoExternalSource,
) -> Result<Vec<RadarDemoRunReport>> {
    let extraction_state = paths.state_dir.join("extraction");
    let tigerstyle_state = paths.state_dir.join("tigerstyle");
    let external_state = paths.state_dir.join("external");
    let radar_state = paths.state_dir.join("radar");

    let _extraction = run_cli(&[
        "extraction-radar".to_owned(),
        "--config".to_owned(),
        paths.extraction_config_path.display().to_string(),
        "--state-dir".to_owned(),
        extraction_state.display().to_string(),
        "--hermes-dry-run".to_owned(),
    ])?;
    let _tigerstyle = run_cli(&[
        "tigerstyle-radar".to_owned(),
        "--config".to_owned(),
        paths.tigerstyle_config_path.display().to_string(),
        "--state-dir".to_owned(),
        tigerstyle_state.display().to_string(),
        "--hermes-dry-run".to_owned(),
    ])?;
    let wrapper_report = if external_source == RadarDemoExternalSource::VericoderWrapper {
        let _wrapper = run_cli(&[
            "external-analysis".to_owned(),
            "wrap-vericoder".to_owned(),
            "--trajectory".to_owned(),
            paths.vericoder_trajectory_path.display().to_string(),
            "--trajectory-digest".to_owned(),
            radar_demo_vericoder_trajectory_digest().to_owned(),
            "--repository-id".to_owned(),
            "repo-a".to_owned(),
            "--selected-text-digest".to_owned(),
            radar_demo_vericoder_selected_text_digest().to_owned(),
            "--output".to_owned(),
            paths.external_artifact_path.display().to_string(),
            "--report".to_owned(),
            paths.vericoder_wrap_report_path.display().to_string(),
        ])?;
        Some(RadarDemoRunReport {
            command: "external-analysis wrap-vericoder".to_owned(),
            state_dir: external_state.display().to_string(),
            report_path: paths.vericoder_wrap_report_path.display().to_string(),
        })
    } else {
        None
    };
    let _external = run_cli(&[
        "external-analysis".to_owned(),
        "--config".to_owned(),
        paths.external_config_path.display().to_string(),
        "--state-dir".to_owned(),
        external_state.display().to_string(),
    ])?;
    let _radar = run_cli(&[
        "radar-correlate".to_owned(),
        "--config".to_owned(),
        paths.radar_config_path.display().to_string(),
        "--state-dir".to_owned(),
        radar_state.display().to_string(),
        "--hermes-dry-run".to_owned(),
    ])?;

    let mut reports = vec![
        RadarDemoRunReport {
            command: "extraction-radar".to_owned(),
            state_dir: extraction_state.display().to_string(),
            report_path: extraction_state
                .join("extraction-report.json")
                .display()
                .to_string(),
        },
        RadarDemoRunReport {
            command: "tigerstyle-radar".to_owned(),
            state_dir: tigerstyle_state.display().to_string(),
            report_path: tigerstyle_state
                .join("tigerstyle-report.json")
                .display()
                .to_string(),
        },
    ];
    if let Some(wrapper_report) = wrapper_report {
        reports.push(wrapper_report);
    }
    reports.push(RadarDemoRunReport {
        command: "external-analysis".to_owned(),
        state_dir: external_state.display().to_string(),
        report_path: external_state
            .join("external-analysis-report.json")
            .display()
            .to_string(),
    });
    reports.push(RadarDemoRunReport {
        command: "radar-correlate".to_owned(),
        state_dir: radar_state.display().to_string(),
        report_path: radar_state
            .join("radar-correlation-report.json")
            .display()
            .to_string(),
    });
    Ok(reports)
}

fn radar_demo_run_commands(
    paths: &RadarDemoPipelinePaths<'_>,
    external_source: RadarDemoExternalSource,
) -> Vec<String> {
    let mut commands = vec![
        format!(
            "changebot extraction-radar --config {} --state-dir {} --hermes-dry-run",
            paths.extraction_config_path.display(),
            paths.state_dir.join("extraction").display()
        ),
        format!(
            "changebot tigerstyle-radar --config {} --state-dir {} --hermes-dry-run",
            paths.tigerstyle_config_path.display(),
            paths.state_dir.join("tigerstyle").display()
        ),
    ];
    if external_source == RadarDemoExternalSource::VericoderWrapper {
        commands.push(format!(
            "changebot external-analysis wrap-vericoder --trajectory {} --trajectory-digest {} --repository-id repo-a --selected-text-digest {} --output {} --report {}",
            paths.vericoder_trajectory_path.display(),
            radar_demo_vericoder_trajectory_digest(),
            radar_demo_vericoder_selected_text_digest(),
            paths.external_artifact_path.display(),
            paths.vericoder_wrap_report_path.display()
        ));
    }
    commands.push(format!(
        "changebot external-analysis --config {} --state-dir {}",
        paths.external_config_path.display(),
        paths.state_dir.join("external").display()
    ));
    commands.push(format!(
        "changebot radar-correlate --config {} --state-dir {} --hermes-dry-run",
        paths.radar_config_path.display(),
        paths.state_dir.join("radar").display()
    ));
    commands
}

fn radar_demo_fixture_paths(
    repo_file: &Path,
    scanner_path: &Path,
    tigerstyle_fixture_path: &Path,
    external_artifact_path: &Path,
    vericoder_trajectory_path: &Path,
    external_source: RadarDemoExternalSource,
) -> Vec<String> {
    let mut paths = vec![
        repo_file.display().to_string(),
        scanner_path.display().to_string(),
        tigerstyle_fixture_path.display().to_string(),
        external_artifact_path.display().to_string(),
    ];
    if external_source == RadarDemoExternalSource::VericoderWrapper {
        paths.push(vericoder_trajectory_path.display().to_string());
    }
    paths
}

fn radar_demo_readme(run_commands: &[String]) -> String {
    let mut readme = "# Changebot radar demo fixture\n\nRun these commands from any checkout with `changebot` on PATH:\n\n```sh\n".to_owned();
    for command in run_commands {
        readme.push_str(command);
        readme.push('\n');
    }
    readme.push_str("```\n");
    readme
}

fn radar_demo_source_file() -> String {
    let mut source = String::new();
    for line in 1..=50 {
        source.push_str(&format!("pub fn line_{line}() {{}}\n"));
    }
    source
}

fn radar_demo_tigerstyle_ndjson() -> &'static str {
    r#"{"version":1,"index":"F1","lint":"no_unwrap","group":"tigerstyle::safety","severity":"error","file":"src/lib.rs","line":12,"column":1,"message":"avoid unwrap","suggestion":"use ?","applicability":"MaybeIncorrect","principle":"Handle All Errors","crate_name":"changebot"}
{"version":1,"index":"F2","lint":"compound_assertion","group":"tigerstyle::safety","severity":"warning","file":"src/lib.rs","line":20,"column":1,"message":"split assertion","suggestion":"assert!(a);","applicability":"MachineApplicable","principle":"Assertion Density","crate_name":"changebot"}
"#
}

fn radar_demo_scanner_json() -> serde_json::Value {
    serde_json::json!({
        "schema_version": "changebot.extraction-scanner.v1",
        "backend": "fixture-scanner",
        "clusters": [{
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
                    "selected_text_digest": radar_demo_vericoder_selected_text_digest()
                },
                {
                    "repository_id": "repo-b",
                    "file_path": "src/util.rs",
                    "language": "rust",
                    "start_line": 4,
                    "end_line": 27,
                    "line_count": 24,
                    "token_count": 80,
                    "selected_text_digest": "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
                }
            ]
        }]
    })
}

fn radar_demo_external_analysis_json() -> serde_json::Value {
    serde_json::json!({
        "schema_version": "changebot.external-analysis.v1",
        "artifact_id": "external-analysis-1",
        "provenance": {
            "tool_kind": "VericoderMvp",
            "tool_version": "0.1.0",
            "invocation_id": "invocation-1",
            "backend_id": "vericoder-mvp",
            "profile_id": "proof-trajectory-import",
            "capabilities": ["ReadOnlyAnalysis", "ProofChecking"]
        },
        "source_artifacts": [{
            "artifact_id": "vericoder-trajectory",
            "path": "artifacts/vericoder-trajectory.json",
            "digest": "sha256:0123456789abcdef",
            "schema_version": "vericoder.trajectory.v1"
        }],
        "observations": [{
            "observation_id": "obs-1",
            "kind": "ProofTrajectory",
            "span": {
                "repository_id": "repo-a",
                "file_path": "src/lib.rs",
                "start_line": 12,
                "end_line": 20,
                "selected_text_digest": radar_demo_vericoder_selected_text_digest()
            },
            "evidence_refs": [{
                "artifact_id": "vericoder-trajectory",
                "path": "artifacts/vericoder-trajectory.json",
                "digest": "sha256:0123456789abcdef",
                "schema_version": "vericoder.trajectory.v1"
            }],
            "confidence_ppm": 900000,
            "reason_code": "proof-accepted",
            "summary": "Vericoder-style proof trajectory accepted for bounded span",
            "bounded_snippet": null
        }],
        "diagnostics": [{
            "severity": "Info",
            "reason_code": "imported",
            "message": "artifact imported",
            "evidence_ref": {
                "artifact_id": "vericoder-trajectory",
                "path": "artifacts/vericoder-trajectory.json",
                "digest": "sha256:0123456789abcdef",
                "schema_version": "vericoder.trajectory.v1"
            }
        }],
        "no_mutation": {
            "status": "Verified",
            "evidence_refs": [{
                "artifact_id": "vericoder-trajectory",
                "path": "artifacts/vericoder-trajectory.json",
                "digest": "sha256:0123456789abcdef",
                "schema_version": "vericoder.trajectory.v1"
            }],
            "reason_code": null
        }
    })
}

fn radar_demo_vericoder_selected_text_digest() -> &'static str {
    "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
}

fn radar_demo_vericoder_trajectory_digest() -> &'static str {
    "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"
}

fn radar_demo_vericoder_trajectory_json() -> serde_json::Value {
    serde_json::json!({
        "id": "radar-demo-vericoder-trajectory-001",
        "schema_version": "vericoder.trajectory-record.v1",
        "status": "Accepted",
        "original_candidate": {
            "id": "radar-demo-shared-helper",
            "node_kind": "Function",
            "source": {
                "path": "src/lib.rs",
                "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            },
            "span": {
                "line_start": 12,
                "line_end": 20
            }
        },
        "oracle_outcome": {
            "exit_status": 0,
            "kind": "Verified",
            "promote_to_trajectory_archive": true,
            "sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "transcript": "fixtures/vericoder-transcript.txt"
        },
        "final_contract": {
            "family": "Bounds"
        },
        "index": {
            "local_record_path": "fixtures/vericoder-trajectory-record.json",
            "proof_family": "Bounds"
        }
    })
}

fn run_external_analysis(args: &[String]) -> Result<String> {
    if args.first().is_some_and(|arg| arg == "wrap-vericoder") {
        let wrap_args = args.get(1..).ok_or(changebot_core::Error::InvalidPolicy {
            field: "external_analysis.wrap_vericoder",
            reason: "missing wrap-vericoder arguments".to_owned(),
        })?;
        return run_external_analysis_wrap_vericoder(wrap_args);
    }

    let options = parse_options(args)?;
    let config_path = require_path(&options, "--config")?;
    let state_dir = require_path(&options, "--state-dir")?;
    let config: ExternalAnalysisConfigFile = read_json_file(&config_path)?;
    fs::create_dir_all(&state_dir).map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "external_analysis.state_dir",
        reason: error.to_string(),
    })?;

    let artifacts_config = external_analysis_artifacts_config(config)?;
    let report = import_external_analysis_artifacts(&artifacts_config)?;
    let input_path = state_dir.join("external-analysis-input.json");
    let report_path = state_dir.join("external-analysis-report.json");
    let mut stages = Vec::with_capacity(2);

    let input = ExternalAnalysisInputArtifact {
        command: "external-analysis".to_owned(),
        artifact_paths: artifacts_config
            .artifact_paths
            .iter()
            .map(|path| path.display().to_string())
            .collect(),
        adapter_registry_count: bounded_u32(artifacts_config.adapters.len())?,
        adapters: artifacts_config.adapters.clone(),
        bounds: artifacts_config.bounds,
        max_artifact_bytes: artifacts_config.max_artifact_bytes,
    };
    write_json_file(&input_path, &input)?;
    stages.push(orchestration_stage("external-analysis-input", &input_path));
    write_json_file(&report_path, &report)?;
    stages.push(orchestration_stage(
        "external-analysis-report",
        &report_path,
    ));

    let orchestration =
        external_analysis_orchestration_report(state_dir, input_path, report_path, report, stages)?;
    to_json(&orchestration)
}

fn run_external_analysis_wrap_vericoder(args: &[String]) -> Result<String> {
    let options = parse_options(args)?;
    let trajectory_path = require_path(&options, "--trajectory")?;
    let output_path = require_path(&options, "--output")?;
    let repository_id = require_string(&options, "--repository-id")?.to_owned();
    let trajectory_digest = require_string(&options, "--trajectory-digest")?.to_owned();
    validate_digest(
        "external_analysis.wrap_vericoder.trajectory_digest",
        &trajectory_digest,
    )?;

    let record: VericoderTrajectoryRecord = read_json_file(&trajectory_path)?;
    let artifact = vericoder_trajectory_external_analysis_artifact(
        &record,
        &trajectory_path,
        &options,
        repository_id,
        trajectory_digest,
    )?;
    artifact.validate(ExternalAnalysisBounds::conservative_default())?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|error| changebot_core::Error::InvalidPolicy {
            field: "external_analysis.wrap_vericoder.output_dir",
            reason: error.to_string(),
        })?;
    }
    write_json_file(&output_path, &artifact)?;
    let report = VericoderTrajectoryWrapperReport {
        command: "external-analysis wrap-vericoder".to_owned(),
        mode: "write".to_owned(),
        status: "ok".to_owned(),
        trajectory_path: trajectory_path.display().to_string(),
        output_path: output_path.display().to_string(),
        artifact_id: artifact.artifact_id,
        observation_count: bounded_u32(artifact.observations.len())?,
        source_artifact_count: bounded_u32(artifact.source_artifacts.len())?,
    };
    if let Some(report_path) = options.path_value("--report")? {
        if let Some(parent) = report_path.parent() {
            fs::create_dir_all(parent).map_err(|error| changebot_core::Error::InvalidPolicy {
                field: "external_analysis.wrap_vericoder.report_dir",
                reason: error.to_string(),
            })?;
        }
        write_json_file(&report_path, &report)?;
    }
    to_json(&report)
}

fn vericoder_trajectory_external_analysis_artifact(
    record: &VericoderTrajectoryRecord,
    trajectory_path: &Path,
    options: &ParsedOptions<'_>,
    repository_id: String,
    trajectory_digest: String,
) -> Result<changebot_core::ExternalAnalysisArtifact> {
    validate_vericoder_trajectory_record(record)?;
    validate_non_empty_cli(
        "external_analysis.wrap_vericoder.repository_id",
        &repository_id,
    )?;
    let artifact_id = options.string_value("--artifact-id").map_or_else(
        || format!("vericoder-trajectory-{}", record.id),
        str::to_owned,
    );
    let invocation_id = options
        .string_value("--invocation-id")
        .map_or_else(|| record.id.clone(), str::to_owned);
    let backend_id = options
        .string_value("--backend-id")
        .map_or_else(|| "vericoder-mvp".to_owned(), str::to_owned);
    let profile_id = options
        .string_value("--profile-id")
        .map_or_else(|| "proof-trajectory-import".to_owned(), str::to_owned);
    let trajectory_artifact_path = options
        .string_value("--trajectory-artifact-path")
        .map_or_else(
            || vericoder_trajectory_artifact_path(record, trajectory_path),
            str::to_owned,
        );
    let file_path = options.string_value("--file-path").map_or_else(
        || record.original_candidate.source.path.clone(),
        str::to_owned,
    );
    let selected_text_digest = options.string_value("--selected-text-digest").map_or_else(
        || format!("sha256:{}", record.original_candidate.source.sha256),
        str::to_owned,
    );
    validate_digest(
        "external_analysis.wrap_vericoder.selected_text_digest",
        &selected_text_digest,
    )?;
    let source_ref = changebot_core::ExternalAnalysisArtifactRef {
        artifact_id: format!("vericoder-trajectory-{}", record.original_candidate.id),
        path: Some(trajectory_artifact_path),
        digest: trajectory_digest,
        schema_version: "vericoder.trajectory-record.v1".to_owned(),
    };
    let summary = vericoder_trajectory_summary(record);
    let observation = changebot_core::ExternalAnalysisObservation {
        observation_id: format!("{}-proof-trajectory", record.original_candidate.id),
        kind: changebot_core::ExternalAnalysisObservationKind::ProofTrajectory,
        span: Some(changebot_core::ExternalAnalysisSpan {
            repository_id,
            file_path,
            start_line: record.original_candidate.span.line_start,
            end_line: record.original_candidate.span.line_end,
            selected_text_digest,
        }),
        evidence_refs: vec![source_ref.clone()],
        confidence_ppm: vericoder_trajectory_confidence(record),
        reason_code: vericoder_trajectory_reason_code(record),
        summary,
        bounded_snippet: None,
    };
    let diagnostic = changebot_core::ExternalAnalysisDiagnostic {
        severity: changebot_core::ExternalAnalysisDiagnosticSeverity::Info,
        reason_code: "vericoder-trajectory-wrapped".to_owned(),
        message:
            "captured Vericoder trajectory record wrapped as report-only external analysis evidence"
                .to_owned(),
        evidence_ref: Some(source_ref.clone()),
    };
    Ok(changebot_core::ExternalAnalysisArtifact {
        schema_version: changebot_core::EXTERNAL_ANALYSIS_SCHEMA_V1.to_owned(),
        artifact_id,
        provenance: changebot_core::ExternalAnalysisToolProvenance {
            tool_kind: changebot_core::ExternalAnalysisToolKind::VericoderMvp,
            tool_version: options.string_value("--tool-version").map(str::to_owned),
            invocation_id,
            backend_id,
            profile_id,
            capabilities: vec![
                changebot_core::ExternalAnalysisCapability::ReadOnlyAnalysis,
                changebot_core::ExternalAnalysisCapability::ProofChecking,
                changebot_core::ExternalAnalysisCapability::StaticAnalysis,
            ],
        },
        source_artifacts: vec![source_ref.clone()],
        observations: vec![observation],
        diagnostics: vec![diagnostic],
        no_mutation: changebot_core::ExternalAnalysisNoMutationEvidence {
            status: changebot_core::ExternalAnalysisNoMutationStatus::Verified,
            evidence_refs: vec![source_ref],
            reason_code: None,
        },
    })
}

fn validate_vericoder_trajectory_record(record: &VericoderTrajectoryRecord) -> Result<()> {
    if record.schema_version != "vericoder.trajectory-record.v1" {
        return invalid_policy(
            "external_analysis.wrap_vericoder.schema_version",
            "unsupported Vericoder trajectory schema",
        );
    }
    validate_non_empty_cli("external_analysis.wrap_vericoder.id", &record.id)?;
    validate_non_empty_cli(
        "external_analysis.wrap_vericoder.original_candidate.id",
        &record.original_candidate.id,
    )?;
    validate_non_empty_cli(
        "external_analysis.wrap_vericoder.original_candidate.source.path",
        &record.original_candidate.source.path,
    )?;
    validate_digest(
        "external_analysis.wrap_vericoder.original_candidate.source.sha256",
        &format!("sha256:{}", record.original_candidate.source.sha256),
    )?;
    if record.original_candidate.span.line_start == 0
        || record.original_candidate.span.line_end < record.original_candidate.span.line_start
    {
        return invalid_policy(
            "external_analysis.wrap_vericoder.original_candidate.span",
            "span lines must be positive and ordered",
        );
    }
    validate_non_empty_cli(
        "external_analysis.wrap_vericoder.oracle_outcome.kind",
        &record.oracle_outcome.kind,
    )?;
    validate_digest(
        "external_analysis.wrap_vericoder.oracle_outcome.sha256",
        &format!("sha256:{}", record.oracle_outcome.sha256),
    )?;
    Ok(())
}

fn vericoder_trajectory_artifact_path(
    record: &VericoderTrajectoryRecord,
    trajectory_path: &Path,
) -> String {
    if let Some(index) = &record.index
        && let Some(path) = &index.local_record_path
    {
        return path.clone();
    }
    trajectory_path
        .file_name()
        .and_then(|name| name.to_str())
        .map_or_else(
            || "vericoder-trajectory-record.json".to_owned(),
            str::to_owned,
        )
}

fn vericoder_trajectory_summary(record: &VericoderTrajectoryRecord) -> String {
    let family = record
        .final_contract
        .as_ref()
        .and_then(|contract| contract.family.as_deref())
        .or_else(|| {
            record
                .index
                .as_ref()
                .and_then(|index| index.proof_family.as_deref())
        })
        .unwrap_or("unknown");
    format!(
        "Vericoder trajectory `{}` status `{}` oracle `{}` exit {} for proof family `{}`",
        record.id,
        record.status.as_deref().unwrap_or("unknown"),
        record.oracle_outcome.kind,
        record.oracle_outcome.exit_status,
        family
    )
}

fn vericoder_trajectory_confidence(record: &VericoderTrajectoryRecord) -> u32 {
    if record.status.as_deref() == Some("Accepted")
        && record.oracle_outcome.kind == "Verified"
        && record.oracle_outcome.exit_status == 0
    {
        900_000
    } else {
        600_000
    }
}

fn vericoder_trajectory_reason_code(record: &VericoderTrajectoryRecord) -> String {
    if record.oracle_outcome.kind == "Verified" && record.oracle_outcome.exit_status == 0 {
        "vericoder-proof-verified".to_owned()
    } else {
        "vericoder-proof-recorded".to_owned()
    }
}

fn validate_digest(field: &'static str, value: &str) -> Result<()> {
    validate_non_empty_cli(field, value)?;
    let digest = value.strip_prefix("sha256:").unwrap_or(value);
    if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return invalid_policy(field, "expected sha256 digest evidence");
    }
    Ok(())
}

fn external_analysis_artifacts_config(
    config: ExternalAnalysisConfigFile,
) -> Result<ExternalAnalysisArtifactsConfig> {
    let mut artifact_paths = Vec::with_capacity(config.artifact_paths.len());
    for path in config.artifact_paths {
        validate_non_empty_cli("external_analysis.artifact_path", &path)?;
        artifact_paths.push(PathBuf::from(path));
    }
    let mut artifacts_config = ExternalAnalysisArtifactsConfig::new(artifact_paths);
    artifacts_config.adapters = config.adapters;
    artifacts_config.bounds = config
        .bounds
        .unwrap_or_else(ExternalAnalysisBounds::conservative_default);
    if let Some(max_artifact_bytes) = config.max_artifact_bytes {
        artifacts_config.max_artifact_bytes = max_artifact_bytes;
    }
    Ok(artifacts_config)
}

fn external_analysis_orchestration_report(
    state_dir: PathBuf,
    input_path: PathBuf,
    report_path: PathBuf,
    report: ExternalAnalysisArtifactsReport,
    stages: Vec<OrchestrationStageReport>,
) -> Result<ExternalAnalysisOrchestrationReport> {
    Ok(ExternalAnalysisOrchestrationReport {
        command: "external-analysis".to_owned(),
        mode: "report-only".to_owned(),
        state_dir: state_dir.display().to_string(),
        input_artifact_path: input_path.display().to_string(),
        report_artifact_path: report_path.display().to_string(),
        accepted_count: report.accepted_count,
        rejected_count: report.rejected_count,
        truncated_count: report.truncated_count,
        unsupported_count: report.unsupported_count,
        observation_count: report.observation_count,
        diagnostic_count: report.diagnostic_count,
        source_artifact_count: bounded_u32(report.source_artifact_refs.len())?,
        adapter_registry_count: report.adapter_registry_count,
        adapter_tool_kind_counts: report.adapter_tool_kind_counts,
        advisory_labels: report.advisory_labels,
        rejection_diagnostic_count: bounded_u32(report.rejection_diagnostics.len())?,
        stage_count: bounded_u32(stages.len())?,
        stages,
    })
}

fn radar_correlation_mode(reasoning_mode: Option<ReasoningStageMode>) -> &'static str {
    match reasoning_mode {
        Some(ReasoningStageMode::DryRun) => "reasoning-dry-run",
        Some(ReasoningStageMode::Execute) => "reasoning-execute",
        None => "report-only",
    }
}

fn radar_correlation_reasoning_requests(
    command: &str,
    report: &RadarCorrelationReport,
    bounds: RunBounds,
) -> Result<ReasoningRequestsArtifact> {
    let mut requests = Vec::new();
    let max_requests = bounds.max_update_batch_size as usize;
    for (index, candidate) in report
        .correlated_candidates
        .iter()
        .take(max_requests)
        .enumerate()
    {
        requests.push(ReasoningRequestArtifact {
            effect_index: bounded_u32(index)?,
            request: radar_correlation_reasoning_request(candidate, report, bounds)?,
        });
    }
    Ok(ReasoningRequestsArtifact {
        command: command.to_owned(),
        request_count: bounded_u32(requests.len())?,
        requests,
    })
}

fn radar_correlation_reasoning_request(
    candidate: &changebot_core::RadarCorrelatedCandidate,
    report: &RadarCorrelationReport,
    bounds: RunBounds,
) -> Result<HermesRequest> {
    let context = radar_correlation_reasoning_context(candidate, report)?;
    Ok(HermesRequest {
        purpose: changebot_core::HermesPurpose::ClassifyRadarCorrelationCandidate,
        prompt: radar_correlation_reasoning_prompt(candidate),
        context,
        response_schema: radar_correlation_reasoning_response_schema(),
        max_context_bytes: bounds.max_release_note_context_bytes,
        max_attempts: bounds.max_retry_attempts,
    })
}

fn radar_correlation_reasoning_context(
    candidate: &changebot_core::RadarCorrelatedCandidate,
    report: &RadarCorrelationReport,
) -> Result<String> {
    #[derive(Serialize)]
    struct Context<'a> {
        candidate: &'a changebot_core::RadarCorrelatedCandidate,
        diagnostics: &'a [changebot_core::RadarCorrelationDiagnostic],
        counts_by_lint: &'a [changebot_core::RadarCorrelationCount],
        counts_by_group: &'a [changebot_core::RadarCorrelationCount],
        counts_by_severity: &'a [changebot_core::RadarCorrelationCount],
    }
    serde_json::to_string(&Context {
        candidate,
        diagnostics: &report.diagnostics,
        counts_by_lint: &report.counts_by_lint,
        counts_by_group: &report.counts_by_group,
        counts_by_severity: &report.counts_by_severity,
    })
    .map_err(|error| changebot_core::Error::InvalidPolicy {
        field: "radar_correlation.reasoning_context",
        reason: error.to_string(),
    })
}

fn radar_correlation_reasoning_prompt(
    candidate: &changebot_core::RadarCorrelatedCandidate,
) -> String {
    format!(
        "Classify correlated extraction candidate `{}`. Decide whether quality-weighted duplicate evidence should be extracted now, queued as refactor work, kept separate, or escalated for human review. Use only the bounded JSON context and return the required typed JSON response.",
        candidate.candidate.cluster_id
    )
}

fn radar_correlation_reasoning_response_schema() -> String {
    "HermesResponse::RadarCorrelationClassification({candidate_id,classification,confidence_ppm,priority_reason,evidence,diagnostic_reasons,requires_human})".to_owned()
}

fn radar_correlation_artifacts_config(
    config: RadarCorrelateConfigFile,
) -> Result<RadarCorrelationArtifactsConfig> {
    validate_non_empty_cli(
        "radar_correlation.extraction_candidates_path",
        &config.extraction_candidates_path,
    )?;
    let tigerstyle_findings = radar_correlation_tigerstyle_sources(config.tigerstyle_findings)?;
    let external_analysis = radar_correlation_external_analysis_sources(config.external_analysis)?;
    let mut artifacts_config = RadarCorrelationArtifactsConfig::new(
        PathBuf::from(config.extraction_candidates_path),
        tigerstyle_findings,
    );
    artifacts_config.external_analysis = external_analysis;
    artifacts_config.external_analysis_bounds = config
        .external_analysis_bounds
        .unwrap_or_else(ExternalAnalysisBounds::conservative_default);
    artifacts_config.policy = config
        .policy
        .unwrap_or_else(RadarCorrelationPolicy::conservative_default);
    artifacts_config.bounds = config
        .bounds
        .unwrap_or_else(RadarCorrelationBounds::conservative_default);
    if let Some(max_artifact_bytes) = config.max_artifact_bytes {
        artifacts_config.max_artifact_bytes = max_artifact_bytes;
    }
    if let Some(max_dashboard_candidate_ids) = config.max_dashboard_candidate_ids {
        artifacts_config.max_dashboard_candidate_ids = max_dashboard_candidate_ids;
    }
    Ok(artifacts_config)
}

fn radar_correlation_tigerstyle_sources(
    sources: Vec<RadarCorrelateTigerstyleSourceConfig>,
) -> Result<Vec<TigerstyleFindingsArtifactSource>> {
    let mut result = Vec::with_capacity(sources.len());
    for source in sources {
        validate_non_empty_cli(
            "radar_correlation.tigerstyle.repository_id",
            &source.repository_id,
        )?;
        validate_non_empty_cli("radar_correlation.tigerstyle.path", &source.path)?;
        result.push(TigerstyleFindingsArtifactSource {
            repository_id: source.repository_id,
            path: PathBuf::from(source.path),
        });
    }
    Ok(result)
}

fn radar_correlation_external_analysis_sources(
    sources: Vec<RadarCorrelateExternalAnalysisSourceConfig>,
) -> Result<Vec<ExternalAnalysisArtifactSource>> {
    let mut result = Vec::with_capacity(sources.len());
    for source in sources {
        validate_non_empty_cli("radar_correlation.external_analysis.path", &source.path)?;
        result.push(ExternalAnalysisArtifactSource {
            path: PathBuf::from(source.path),
        });
    }
    Ok(result)
}
