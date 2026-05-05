use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use changebot_core::{
    Error, Result, TigerstyleFinding, TigerstyleFixability, TigerstyleGroup,
    TigerstyleQualityReport, TigerstyleRadarBounds, TigerstyleRunStatus, TigerstyleRunnerMetadata,
    TigerstyleSeverity, TigerstyleThresholdPolicy, build_tigerstyle_quality_report,
};
use serde::Deserialize;

const DEFAULT_TIGERSTYLE_COMMAND: &[&str] =
    &["cargo", "tigerstyle", "check", "--output-format", "json"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TigerstyleScannerReport {
    pub backend: String,
    pub report: TigerstyleQualityReport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TigerstyleScannerConfig {
    pub repository_root: PathBuf,
    pub command_args: Vec<String>,
    pub tool_version: Option<String>,
    pub policy: TigerstyleThresholdPolicy,
    pub bounds: TigerstyleRadarBounds,
}

impl TigerstyleScannerConfig {
    pub fn default_for_repository(repository_root: PathBuf) -> Self {
        Self {
            repository_root,
            command_args: DEFAULT_TIGERSTYLE_COMMAND
                .iter()
                .map(|value| String::from(*value))
                .collect(),
            tool_version: None,
            policy: TigerstyleThresholdPolicy::smoke(),
            bounds: TigerstyleRadarBounds::conservative_default(),
        }
    }
}

pub fn read_tigerstyle_fixture_report(
    path: &Path,
    policy: TigerstyleThresholdPolicy,
    bounds: TigerstyleRadarBounds,
) -> Result<TigerstyleScannerReport> {
    validate_fixture_path(path)?;
    let metadata = fs::metadata(path).map_err(|error| Error::InvalidPolicy {
        field: "tigerstyle.scanner.fixture",
        reason: format!("fixture unavailable: {error}"),
    })?;
    if !metadata.is_file() {
        return Err(scanner_backend_unavailable("fixture path is not a file"));
    }
    if metadata.len() > u64::from(bounds.max_stdout_bytes) {
        return Err(Error::BoundExceeded {
            field: "tigerstyle.scanner.stdout_bytes",
            actual: u32::MAX,
            max: bounds.max_stdout_bytes,
        });
    }
    let ndjson = fs::read_to_string(path).map_err(|error| Error::InvalidPolicy {
        field: "tigerstyle.scanner.fixture",
        reason: format!("unable to read fixture: {error}"),
    })?;
    parse_tigerstyle_ndjson_report(
        &ndjson,
        TigerstyleRunnerMetadata {
            status: TigerstyleRunStatus::Findings,
            command_args: vec![String::from("fixture")],
            tool_version: None,
            stdout_bytes: bounded_len(&ndjson),
            stderr_bytes: 0,
            parsed_findings: 0,
            truncated: false,
        },
        policy,
        bounds,
    )
}

pub fn run_tigerstyle_scanner(config: &TigerstyleScannerConfig) -> Result<TigerstyleScannerReport> {
    validate_scanner_config(config)?;
    let Some((program, args)) = config.command_args.split_first() else {
        return Err(scanner_backend_unavailable("command is empty"));
    };
    let output = Command::new(program)
        .args(args)
        .current_dir(&config.repository_root)
        .output();
    let output = match output {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return backend_unavailable_report(config);
        }
        Err(error) => {
            return Err(Error::InvalidPolicy {
                field: "tigerstyle.scanner.backend",
                reason: format!("unable to run tigerstyle command: {error}"),
            });
        }
    };
    validate_output_size(
        "tigerstyle.scanner.stdout_bytes",
        output.stdout.len(),
        config.bounds.max_stdout_bytes,
    )?;
    validate_output_size(
        "tigerstyle.scanner.stderr_bytes",
        output.stderr.len(),
        config.bounds.max_stderr_bytes,
    )?;
    let stdout = String::from_utf8(output.stdout).map_err(|error| Error::InvalidPolicy {
        field: "tigerstyle.scanner.stdout",
        reason: format!("stdout is not utf-8: {error}"),
    })?;
    let status = status_from_output(output.status.success(), stdout.trim().is_empty());
    parse_tigerstyle_ndjson_report(
        &stdout,
        TigerstyleRunnerMetadata {
            status,
            command_args: config.command_args.clone(),
            tool_version: config.tool_version.clone(),
            stdout_bytes: bounded_len(&stdout),
            stderr_bytes: bounded_usize(output.stderr.len()),
            parsed_findings: 0,
            truncated: contains_truncation_marker(&stdout),
        },
        config.policy.clone(),
        config.bounds,
    )
}

pub fn parse_tigerstyle_ndjson_report(
    ndjson: &str,
    mut runner: TigerstyleRunnerMetadata,
    policy: TigerstyleThresholdPolicy,
    bounds: TigerstyleRadarBounds,
) -> Result<TigerstyleScannerReport> {
    validate_output_size(
        "tigerstyle.scanner.stdout_bytes",
        ndjson.len(),
        bounds.max_stdout_bytes,
    )?;
    let findings = parse_tigerstyle_findings(ndjson, bounds)?;
    runner.parsed_findings = bounded_usize(findings.len());
    if runner.status == TigerstyleRunStatus::Clean && !findings.is_empty() {
        runner.status = TigerstyleRunStatus::Findings;
    }
    let report = build_tigerstyle_quality_report(findings, runner, policy, bounds)?;
    Ok(TigerstyleScannerReport {
        backend: String::from("cargo-tigerstyle"),
        report,
    })
}

fn parse_tigerstyle_findings(
    ndjson: &str,
    bounds: TigerstyleRadarBounds,
) -> Result<Vec<TigerstyleFinding>> {
    let mut findings = Vec::new();
    for (line_index, line) in ndjson.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        validate_output_size(
            "tigerstyle.scanner.line_bytes",
            trimmed.len(),
            bounds.max_stdout_bytes,
        )?;
        let raw: RawTigerstyleFinding =
            serde_json::from_str(trimmed).map_err(|error| Error::InvalidPolicy {
                field: "tigerstyle.scanner.output",
                reason: format!("malformed tigerstyle JSON line: {error}"),
            })?;
        findings.push(raw.into_finding(line_index)?);
        validate_output_size(
            "tigerstyle.scanner.findings",
            findings.len(),
            bounds.max_findings,
        )?;
    }
    Ok(findings)
}

fn backend_unavailable_report(config: &TigerstyleScannerConfig) -> Result<TigerstyleScannerReport> {
    let runner = TigerstyleRunnerMetadata {
        status: TigerstyleRunStatus::BackendUnavailable,
        command_args: config.command_args.clone(),
        tool_version: config.tool_version.clone(),
        stdout_bytes: 0,
        stderr_bytes: 0,
        parsed_findings: 0,
        truncated: false,
    };
    let report =
        build_tigerstyle_quality_report(Vec::new(), runner, config.policy.clone(), config.bounds)?;
    Ok(TigerstyleScannerReport {
        backend: String::from("cargo-tigerstyle"),
        report,
    })
}

fn validate_scanner_config(config: &TigerstyleScannerConfig) -> Result<()> {
    config.bounds.validate()?;
    if config.repository_root.as_os_str().is_empty() {
        return Err(scanner_backend_unavailable("repository root is empty"));
    }
    if !config.repository_root.is_dir() {
        return Err(scanner_backend_unavailable(
            "repository root is not a directory",
        ));
    }
    if config.command_args.is_empty() {
        return Err(scanner_backend_unavailable("command is empty"));
    }
    validate_output_size(
        "tigerstyle.scanner.command_args",
        config.command_args.len(),
        config.bounds.max_command_args,
    )
}

fn validate_fixture_path(path: &Path) -> Result<()> {
    if path.as_os_str().is_empty() {
        return Err(scanner_backend_unavailable("fixture path is empty"));
    }
    Ok(())
}

fn validate_output_size(field: &'static str, actual: usize, max: u32) -> Result<()> {
    if actual > max as usize {
        return Err(Error::BoundExceeded {
            field,
            actual: u32::MAX,
            max,
        });
    }
    Ok(())
}

fn scanner_backend_unavailable(reason: &str) -> Error {
    Error::InvalidPolicy {
        field: "tigerstyle.scanner.backend",
        reason: String::from(reason),
    }
}

fn status_from_output(is_success: bool, is_stdout_empty: bool) -> TigerstyleRunStatus {
    if !is_success {
        return TigerstyleRunStatus::ToolFailed;
    }
    if is_stdout_empty {
        return TigerstyleRunStatus::Clean;
    }
    TigerstyleRunStatus::Findings
}

fn contains_truncation_marker(output: &str) -> bool {
    output.contains("[truncated]") || output.contains("<truncated>")
}

fn bounded_len(value: &str) -> u32 {
    bounded_usize(value.len())
}

fn bounded_usize(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

#[derive(Debug, Deserialize)]
struct RawTigerstyleFinding {
    index: Option<String>,
    lint: String,
    group: String,
    severity: String,
    file: String,
    line: u32,
    column: u32,
    message: String,
    suggestion: Option<String>,
    applicability: Option<String>,
    principle: Option<String>,
    crate_name: String,
}

impl RawTigerstyleFinding {
    fn into_finding(self, line_index: usize) -> Result<TigerstyleFinding> {
        let finding_id = self.index.unwrap_or_else(|| format!("F{}", line_index + 1));
        Ok(TigerstyleFinding {
            finding_id,
            lint: self.lint,
            group: parse_group(&self.group),
            severity: parse_severity(&self.severity),
            file_path: self.file,
            line: self.line,
            column: self.column,
            message: self.message,
            suggestion: self.suggestion,
            fixability: parse_fixability(self.applicability.as_deref()),
            principle: self
                .principle
                .unwrap_or_else(|| String::from("Unspecified")),
            crate_name: self.crate_name,
            rank_score: 0,
        })
    }
}

fn parse_group(group: &str) -> TigerstyleGroup {
    match group {
        "tigerstyle::safety" | "safety" => TigerstyleGroup::Safety,
        "tigerstyle::naming" | "naming" => TigerstyleGroup::Naming,
        "tigerstyle::structure" | "structure" => TigerstyleGroup::Structure,
        "tigerstyle::purity" | "purity" => TigerstyleGroup::Purity,
        "tigerstyle::concurrency" | "concurrency" => TigerstyleGroup::Concurrency,
        "tigerstyle::performance" | "performance" => TigerstyleGroup::Performance,
        _ => TigerstyleGroup::Unknown,
    }
}

fn parse_severity(severity: &str) -> TigerstyleSeverity {
    match severity {
        "warning" | "warn" => TigerstyleSeverity::Warning,
        "error" => TigerstyleSeverity::Error,
        _ => TigerstyleSeverity::Unknown,
    }
}

fn parse_fixability(applicability: Option<&str>) -> TigerstyleFixability {
    match applicability {
        None => TigerstyleFixability::NotFixable,
        Some("MachineApplicable") => TigerstyleFixability::MachineApplicable,
        Some("MaybeIncorrect") => TigerstyleFixability::MaybeIncorrect,
        Some("HasPlaceholders") => TigerstyleFixability::HasPlaceholders,
        Some(_) => TigerstyleFixability::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use changebot_core::TigerstyleAlertStatus;

    #[test]
    fn parses_fixture_ndjson_into_ranked_report() {
        let result = parse_tigerstyle_ndjson_report(
            valid_ndjson(),
            fixture_runner(TigerstyleRunStatus::Findings, valid_ndjson()),
            TigerstyleThresholdPolicy::smoke(),
            TigerstyleRadarBounds::conservative_default(),
        );

        assert!(result.is_ok());
        let Ok(result) = result else {
            return;
        };
        assert_eq!(result.backend, "cargo-tigerstyle");
        assert_eq!(result.report.summary.finding_count, 2);
        assert_eq!(result.report.runner.parsed_findings, 2);
        assert_eq!(result.report.summary.severity_counts.errors, 1);
        let first = result.report.findings.first();
        assert!(first.is_some());
        if let Some(first) = first {
            assert!(first.rank_score > 0);
            assert_eq!(first.lint, "no_unwrap");
        }
    }

    #[test]
    fn malformed_json_line_fails_closed() {
        let result = parse_tigerstyle_ndjson_report(
            "{not-json}\n",
            fixture_runner(TigerstyleRunStatus::Findings, "{not-json}\n"),
            TigerstyleThresholdPolicy::smoke(),
            TigerstyleRadarBounds::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "tigerstyle.scanner.output",
                ..
            })
        ));
    }

    #[test]
    fn unknown_group_fails_in_core_validation() {
        let result = parse_tigerstyle_ndjson_report(
            unknown_group_ndjson(),
            fixture_runner(TigerstyleRunStatus::Findings, unknown_group_ndjson()),
            TigerstyleThresholdPolicy::smoke(),
            TigerstyleRadarBounds::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "tigerstyle.finding.group",
                ..
            })
        ));
    }

    #[test]
    fn nonzero_tool_status_is_preserved_without_raw_stderr() {
        let root = make_temp_root("tool-failed");
        let fixture_path = root.join("tigerstyle.ndjson");
        let write_result = fs::write(&fixture_path, valid_ndjson());
        assert!(write_result.is_ok());
        let command_args = vec![
            String::from("sh"),
            String::from("-c"),
            format!(
                "cat '{}' && printf fail >&2 && exit 7",
                fixture_path.display()
            ),
        ];
        let config = TigerstyleScannerConfig {
            repository_root: root.clone(),
            command_args,
            tool_version: Some(String::from("fixture-0.1")),
            policy: TigerstyleThresholdPolicy::smoke(),
            bounds: TigerstyleRadarBounds::conservative_default(),
        };

        let result = run_tigerstyle_scanner(&config);
        let _ = fs::remove_dir_all(root);

        assert!(result.is_ok());
        let Ok(result) = result else {
            return;
        };
        assert_eq!(result.report.runner.status, TigerstyleRunStatus::ToolFailed);
        assert_eq!(result.report.runner.parsed_findings, 2);
        assert_eq!(
            result.report.summary.alert_status,
            TigerstyleAlertStatus::Fail
        );
    }

    #[test]
    fn unavailable_binary_returns_bounded_backend_report() {
        let root = make_temp_root("unavailable");
        let config = TigerstyleScannerConfig {
            repository_root: root.clone(),
            command_args: vec![String::from("changebot-definitely-missing-tigerstyle")],
            tool_version: None,
            policy: TigerstyleThresholdPolicy::smoke(),
            bounds: TigerstyleRadarBounds::conservative_default(),
        };

        let result = run_tigerstyle_scanner(&config);
        let _ = fs::remove_dir_all(root);

        assert!(result.is_ok());
        let Ok(result) = result else {
            return;
        };
        assert_eq!(
            result.report.runner.status,
            TigerstyleRunStatus::BackendUnavailable
        );
        assert_eq!(result.report.summary.finding_count, 0);
    }

    #[test]
    fn oversized_output_fails_closed() {
        let bounds = TigerstyleRadarBounds {
            max_stdout_bytes: 16,
            ..TigerstyleRadarBounds::conservative_default()
        };
        let result = parse_tigerstyle_ndjson_report(
            valid_ndjson(),
            fixture_runner(TigerstyleRunStatus::Findings, valid_ndjson()),
            TigerstyleThresholdPolicy::smoke(),
            bounds,
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "tigerstyle.scanner.stdout_bytes",
                ..
            })
        ));
    }

    #[test]
    fn fixture_read_does_not_mutate_repository_source()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = make_temp_root("no-mutation");
        let source_path = root.join("src/lib.rs");
        let output_path = root.join("tigerstyle.ndjson");
        fs::create_dir_all(root.join("src"))?;
        fs::write(&source_path, "pub fn value() -> u32 { 1 }\n")?;
        fs::write(&output_path, valid_ndjson())?;
        let before = fs::read_to_string(&source_path)?;

        let result = read_tigerstyle_fixture_report(
            &output_path,
            TigerstyleThresholdPolicy::smoke(),
            TigerstyleRadarBounds::conservative_default(),
        );
        let after = fs::read_to_string(&source_path)?;
        fs::remove_dir_all(root)?;

        assert!(result.is_ok());
        assert_eq!(before, after);
        Ok(())
    }

    fn fixture_runner(status: TigerstyleRunStatus, stdout: &str) -> TigerstyleRunnerMetadata {
        TigerstyleRunnerMetadata {
            status,
            command_args: vec![String::from("fixture")],
            tool_version: None,
            stdout_bytes: bounded_len(stdout),
            stderr_bytes: 0,
            parsed_findings: 0,
            truncated: false,
        }
    }

    fn make_temp_root(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "changebot-tigerstyle-scanner-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let create_result = fs::create_dir_all(&root);
        assert!(create_result.is_ok());
        root
    }

    fn valid_ndjson() -> &'static str {
        r#"{"version":1,"index":"F1","lint":"no_unwrap","group":"tigerstyle::safety","severity":"error","file":"crates/core/src/lib.rs","line":12,"column":9,"message":"avoid unwrap in production code","suggestion":"use ?","applicability":"MaybeIncorrect","principle":"Handle All Errors","crate_name":"changebot-core"}
{"version":1,"index":"F2","lint":"compound_assertion","group":"tigerstyle::safety","severity":"warning","file":"crates/core/src/lib.rs","line":20,"column":1,"message":"split compound assertions","suggestion":"assert!(a); assert!(b);","applicability":"MachineApplicable","principle":"Assertion Density","crate_name":"changebot-core"}
"#
    }

    fn unknown_group_ndjson() -> &'static str {
        r#"{"version":1,"index":"F3","lint":"mystery","group":"tigerstyle::mystery","severity":"warning","file":"src/lib.rs","line":1,"column":1,"message":"unknown group","suggestion":null,"applicability":null,"principle":"Unknown","crate_name":"demo"}
"#
    }
}
