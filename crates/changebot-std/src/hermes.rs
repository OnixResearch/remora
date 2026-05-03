use std::fs::{File, remove_file};
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};

use changebot_core::{
    Error, HermesRequest, HermesResponse as TypedHermesResponse, Result, RunBounds,
    validate_hermes_response,
};

use crate::shell::{HermesClient, HermesResponse};

const MAX_HERMES_BINARY_BYTES: usize = 256;
const MAX_HERMES_ARG_BYTES: usize = 512;
const MAX_HERMES_ATTEMPTS: u32 = 4;
const MAX_HERMES_TIMEOUT_SECS: u64 = 600;
const POLL_INTERVAL_MS: u64 = 25;
static COMMAND_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HermesCliConfig {
    pub binary: String,
    pub model: Option<String>,
    pub provider: Option<String>,
    pub toolsets: Option<String>,
    pub timeout_secs: u64,
    pub max_stdout_bytes: u32,
    pub max_stderr_bytes: u32,
    pub bounds: RunBounds,
}

impl HermesCliConfig {
    pub fn default_for_bounds(bounds: RunBounds) -> Self {
        Self {
            binary: String::from("hermes"),
            model: None,
            provider: None,
            toolsets: None,
            timeout_secs: 120,
            max_stdout_bytes: bounds.max_release_note_context_bytes,
            max_stderr_bytes: 16 * 1024,
            bounds,
        }
    }

    pub fn validate(&self) -> Result<()> {
        validate_non_empty("hermes_cli.binary", &self.binary)?;
        validate_text_bytes(
            "hermes_cli.binary_bytes",
            &self.binary,
            bounded_usize_to_u32(MAX_HERMES_BINARY_BYTES),
        )?;
        validate_optional_arg("hermes_cli.model", self.model.as_deref())?;
        validate_optional_arg("hermes_cli.provider", self.provider.as_deref())?;
        validate_optional_arg("hermes_cli.toolsets", self.toolsets.as_deref())?;
        if self.timeout_secs == 0 || self.timeout_secs > MAX_HERMES_TIMEOUT_SECS {
            return Err(Error::InvalidPolicy {
                field: "hermes_cli.timeout_secs",
                reason: format!("timeout must be between 1 and {MAX_HERMES_TIMEOUT_SECS} seconds"),
            });
        }
        validate_positive("hermes_cli.max_stdout_bytes", self.max_stdout_bytes)?;
        validate_positive("hermes_cli.max_stderr_bytes", self.max_stderr_bytes)?;
        self.bounds.validate()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HermesCommandInvocation {
    pub program: String,
    pub args: Vec<String>,
    pub timeout_secs: u64,
    pub max_stdout_bytes: u32,
    pub max_stderr_bytes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HermesCommandOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
}

pub trait HermesCommandRunner {
    fn run(&self, invocation: &HermesCommandInvocation) -> Result<HermesCommandOutput>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct StdHermesCommandRunner;

impl HermesCommandRunner for StdHermesCommandRunner {
    fn run(&self, invocation: &HermesCommandInvocation) -> Result<HermesCommandOutput> {
        run_command_with_bounded_output(invocation)
    }
}

pub struct HermesCliClient<R> {
    config: HermesCliConfig,
    runner: R,
}

impl HermesCliClient<StdHermesCommandRunner> {
    pub fn new(config: HermesCliConfig) -> Self {
        Self {
            config,
            runner: StdHermesCommandRunner,
        }
    }
}

impl<R> HermesCliClient<R> {
    pub fn with_runner(config: HermesCliConfig, runner: R) -> Self {
        Self { config, runner }
    }

    pub fn validate_request(&self, request: &HermesRequest) -> Result<()> {
        self.config.validate()?;
        validate_non_empty("hermes_request.prompt", &request.prompt)?;
        validate_non_empty("hermes_request.response_schema", &request.response_schema)?;
        validate_text_bytes(
            "hermes_request.context_bytes",
            &request.context,
            request.max_context_bytes,
        )?;
        if request.max_attempts == 0 || request.max_attempts > MAX_HERMES_ATTEMPTS {
            return Err(Error::InvalidPolicy {
                field: "hermes_request.max_attempts",
                reason: format!("attempts must be between 1 and {MAX_HERMES_ATTEMPTS}"),
            });
        }
        Ok(())
    }
}

impl<R: HermesCommandRunner> HermesClient for HermesCliClient<R> {
    fn ask(&self, request: &HermesRequest) -> Result<HermesResponse> {
        self.validate_request(request)?;
        let prompt = build_hermes_prompt(request)?;
        let mut last_error = None;
        for _attempt in 0..request.max_attempts {
            let invocation = self.build_invocation(&prompt);
            match self.runner.run(&invocation) {
                Ok(output) => match validate_command_output(request, output, self.config.bounds) {
                    Ok(response) => return Ok(response),
                    Err(error) => last_error = Some(error),
                },
                Err(error) => last_error = Some(error),
            }
        }
        Err(last_error.unwrap_or_else(|| Error::InvalidPolicy {
            field: "hermes_cli.attempts",
            reason: String::from("Hermes request was not attempted"),
        }))
    }
}

impl<R> HermesCliClient<R> {
    fn build_invocation(&self, prompt: &str) -> HermesCommandInvocation {
        let mut args = vec![String::from("--oneshot"), prompt.to_owned()];
        if let Some(model) = &self.config.model {
            args.push(String::from("--model"));
            args.push(model.clone());
        }
        if let Some(provider) = &self.config.provider {
            args.push(String::from("--provider"));
            args.push(provider.clone());
        }
        if let Some(toolsets) = &self.config.toolsets {
            args.push(String::from("--toolsets"));
            args.push(toolsets.clone());
        }
        HermesCommandInvocation {
            program: self.config.binary.clone(),
            args,
            timeout_secs: self.config.timeout_secs,
            max_stdout_bytes: self.config.max_stdout_bytes,
            max_stderr_bytes: self.config.max_stderr_bytes,
        }
    }
}

fn build_hermes_prompt(request: &HermesRequest) -> Result<String> {
    let prompt = format!(
        "Changebot is executing a bounded Hermes reasoning effect.\n\
Return ONLY valid JSON matching Changebot's externally tagged serde enum.\n\
Example shape: {{\"RiskAssessment\":{{\"risk\":\"High\",\"summary\":\"...\",\"requires_human\":true,\"evidence\":[\"...\"]}}}}\n\
Purpose: {:?}\n\
Expected response schema: {}\n\
Operator prompt: {}\n\
Bounded context follows. Do not include markdown fences.\n{}",
        request.purpose, request.response_schema, request.prompt, request.context
    );
    validate_text_bytes(
        "hermes_cli.prompt_bytes",
        &prompt,
        request.max_context_bytes.saturating_add(16 * 1024),
    )?;
    Ok(prompt)
}

fn validate_command_output(
    request: &HermesRequest,
    output: HermesCommandOutput,
    bounds: RunBounds,
) -> Result<HermesResponse> {
    if output.timed_out {
        return Err(Error::InvalidPolicy {
            field: "hermes_cli.timeout",
            reason: String::from("Hermes command timed out"),
        });
    }
    if output.exit_code != 0 {
        return Err(Error::InvalidPolicy {
            field: "hermes_cli.exit_code",
            reason: format!("Hermes command exited with {}", output.exit_code),
        });
    }
    validate_text_bytes(
        "hermes_cli.stdout_bytes",
        &output.stdout,
        bounded_usize_to_u32(output.stdout.len()).min(bounds.max_generated_diff_bytes),
    )?;
    let typed_response: TypedHermesResponse =
        serde_json::from_str(output.stdout.trim()).map_err(|error| Error::InvalidPolicy {
            field: "hermes_cli.stdout_json",
            reason: format!("Hermes output was not valid typed JSON: {error}"),
        })?;
    validate_hermes_response(request.purpose, &typed_response, bounds)?;
    let validated_summary = summarize_typed_response(&typed_response);
    Ok(HermesResponse {
        raw_response: output.stdout,
        validated_summary,
        typed_response,
    })
}

fn summarize_typed_response(response: &TypedHermesResponse) -> String {
    match response {
        TypedHermesResponse::RiskAssessment(response) => response.summary.clone(),
        TypedHermesResponse::ReleaseNoteSynthesis(response) => response.summary.clone(),
        TypedHermesResponse::DiffReview(response) => response
            .summary
            .clone()
            .unwrap_or_else(|| String::from("validated Hermes diff review")),
        TypedHermesResponse::CheckRepair(response) => response.summary.clone(),
        TypedHermesResponse::SuggestedPatch(response) => response.rationale.clone(),
        TypedHermesResponse::ChangeRequestDescription(response) => response.risk_summary.clone(),
    }
}

fn run_command_with_bounded_output(
    invocation: &HermesCommandInvocation,
) -> Result<HermesCommandOutput> {
    let (stdout_path, stderr_path) = command_output_paths();
    let stdout_file = File::create(&stdout_path).map_err(|error| Error::InvalidPolicy {
        field: "hermes_cli.stdout_file",
        reason: format!("failed to create stdout capture file: {error}"),
    })?;
    let stderr_file = File::create(&stderr_path).map_err(|error| Error::InvalidPolicy {
        field: "hermes_cli.stderr_file",
        reason: format!("failed to create stderr capture file: {error}"),
    })?;

    let mut child = Command::new(&invocation.program)
        .args(&invocation.args)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout_file))
        .stderr(Stdio::from(stderr_file))
        .spawn()
        .map_err(|error| Error::InvalidPolicy {
            field: "hermes_cli.spawn",
            reason: format!("failed to spawn Hermes command: {error}"),
        })?;

    let deadline = Instant::now() + Duration::from_secs(invocation.timeout_secs);
    let mut timed_out = false;
    let status = loop {
        match child.try_wait().map_err(|error| Error::InvalidPolicy {
            field: "hermes_cli.wait",
            reason: format!("failed to wait for Hermes command: {error}"),
        })? {
            Some(status) => break status,
            None if Instant::now() >= deadline => {
                timed_out = true;
                let _ = child.kill();
                let status = child.wait().map_err(|error| Error::InvalidPolicy {
                    field: "hermes_cli.wait",
                    reason: format!("failed to wait for killed Hermes command: {error}"),
                })?;
                break status;
            }
            None => sleep(Duration::from_millis(POLL_INTERVAL_MS)),
        }
    };

    let stdout = read_bounded_file(
        "hermes_cli.stdout_bytes",
        &stdout_path,
        invocation.max_stdout_bytes,
    )?;
    let stderr = read_bounded_file(
        "hermes_cli.stderr_bytes",
        &stderr_path,
        invocation.max_stderr_bytes,
    )?;
    let _ = remove_file(&stdout_path);
    let _ = remove_file(&stderr_path);
    Ok(HermesCommandOutput {
        exit_code: status.code().unwrap_or(-1),
        stdout,
        stderr,
        timed_out,
    })
}

fn command_output_paths() -> (PathBuf, PathBuf) {
    let id = COMMAND_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let mut stdout = std::env::temp_dir();
    stdout.push(format!("changebot-hermes-{pid}-{id}.stdout"));
    let mut stderr = std::env::temp_dir();
    stderr.push(format!("changebot-hermes-{pid}-{id}.stderr"));
    (stdout, stderr)
}

fn read_bounded_file(field: &'static str, path: &PathBuf, max_bytes: u32) -> Result<String> {
    let mut file = File::open(path).map_err(|error| Error::InvalidPolicy {
        field,
        reason: format!("failed to open command output: {error}"),
    })?;
    let mut bytes = Vec::new();
    let limit = usize::try_from(max_bytes).unwrap_or(usize::MAX);
    file.by_ref()
        .take((limit.saturating_add(1)) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| Error::InvalidPolicy {
            field,
            reason: format!("failed to read command output: {error}"),
        })?;
    if bytes.len() > limit {
        return Err(Error::BoundExceeded {
            field,
            actual: bounded_usize_to_u32(bytes.len()),
            max: max_bytes,
        });
    }
    String::from_utf8(bytes).map_err(|error| Error::InvalidPolicy {
        field,
        reason: format!("command output was not UTF-8: {error}"),
    })
}

fn validate_optional_arg(field: &'static str, value: Option<&str>) -> Result<()> {
    if let Some(value) = value {
        validate_non_empty(field, value)?;
        validate_text_bytes(field, value, bounded_usize_to_u32(MAX_HERMES_ARG_BYTES))?;
    }
    Ok(())
}

fn validate_positive(field: &'static str, value: u32) -> Result<()> {
    if value == 0 {
        return Err(Error::InvalidBound { field });
    }
    Ok(())
}

fn validate_non_empty(field: &'static str, value: &str) -> Result<()> {
    if value.is_empty() {
        return Err(Error::InvalidPolicy {
            field,
            reason: String::from("field must not be empty"),
        });
    }
    Ok(())
}

fn validate_text_bytes(field: &'static str, value: &str, max: u32) -> Result<()> {
    let actual = bounded_usize_to_u32(value.len());
    if actual > max {
        return Err(Error::BoundExceeded { field, actual, max });
    }
    Ok(())
}

fn bounded_usize_to_u32(value: usize) -> u32 {
    if value > u32::MAX as usize {
        return u32::MAX;
    }
    value as u32
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use changebot_core::{HermesPurpose, RiskAssessmentResponse, RiskLevel};

    use super::*;

    struct FakeRunner {
        outputs: RefCell<Vec<Result<HermesCommandOutput>>>,
        invocations: RefCell<Vec<HermesCommandInvocation>>,
    }

    impl FakeRunner {
        fn new(outputs: Vec<Result<HermesCommandOutput>>) -> Self {
            Self {
                outputs: RefCell::new(outputs),
                invocations: RefCell::new(Vec::new()),
            }
        }
    }

    impl HermesCommandRunner for FakeRunner {
        fn run(&self, invocation: &HermesCommandInvocation) -> Result<HermesCommandOutput> {
            self.invocations.borrow_mut().push(invocation.clone());
            self.outputs.borrow_mut().remove(0)
        }
    }

    #[test]
    fn hermes_cli_client_validates_typed_risk_response() {
        let output = HermesCommandOutput {
            exit_code: 0,
            stdout: String::from(
                r#"{"RiskAssessment":{"risk":"High","summary":"major migration","requires_human":true,"evidence":["major update"]}}"#,
            ),
            stderr: String::new(),
            timed_out: false,
        };
        let runner = FakeRunner::new(vec![Ok(output)]);
        let client = HermesCliClient::with_runner(
            HermesCliConfig::default_for_bounds(RunBounds::conservative_default()),
            runner,
        );

        let result = client.ask(&risk_request());
        assert!(result.is_ok());
        let Ok(response) = result else {
            return;
        };

        assert_eq!(response.validated_summary, "major migration");
        assert_eq!(
            response.typed_response,
            TypedHermesResponse::RiskAssessment(RiskAssessmentResponse {
                risk: RiskLevel::High,
                summary: String::from("major migration"),
                requires_human: true,
                evidence: vec![String::from("major update")],
            })
        );
    }

    #[test]
    fn hermes_cli_client_rejects_malformed_json() {
        let output = HermesCommandOutput {
            exit_code: 0,
            stdout: String::from("not json"),
            stderr: String::new(),
            timed_out: false,
        };
        let client = HermesCliClient::with_runner(
            HermesCliConfig::default_for_bounds(RunBounds::conservative_default()),
            FakeRunner::new(vec![Ok(output)]),
        );

        assert!(matches!(
            client.ask(&risk_request()),
            Err(Error::InvalidPolicy {
                field: "hermes_cli.stdout_json",
                ..
            })
        ));
    }

    #[test]
    fn hermes_cli_client_rejects_mismatched_response_variant() {
        let output = HermesCommandOutput {
            exit_code: 0,
            stdout: String::from(
                r#"{"ReleaseNoteSynthesis":{"summary":"notes","notable_changes":["change"],"breaking_changes":[],"source_count":1}}"#,
            ),
            stderr: String::new(),
            timed_out: false,
        };
        let client = HermesCliClient::with_runner(
            HermesCliConfig::default_for_bounds(RunBounds::conservative_default()),
            FakeRunner::new(vec![Ok(output)]),
        );

        assert!(matches!(
            client.ask(&risk_request()),
            Err(Error::InvalidPolicy {
                field: "hermes_response.purpose",
                ..
            })
        ));
    }

    #[test]
    fn hermes_cli_client_rejects_oversized_context_before_spawn() {
        let client = HermesCliClient::with_runner(
            HermesCliConfig::default_for_bounds(RunBounds::conservative_default()),
            FakeRunner::new(Vec::new()),
        );
        let mut request = risk_request();
        request.context = String::from("abcdef");
        request.max_context_bytes = 5;

        assert!(matches!(
            client.ask(&request),
            Err(Error::BoundExceeded {
                field: "hermes_request.context_bytes",
                actual: 6,
                max: 5,
            })
        ));
    }

    #[test]
    fn hermes_cli_client_retries_bounded_attempts() {
        let first = Err(Error::InvalidPolicy {
            field: "hermes_cli.spawn",
            reason: String::from("transient"),
        });
        let second = Ok(HermesCommandOutput {
            exit_code: 0,
            stdout: String::from(
                r#"{"RiskAssessment":{"risk":"Low","summary":"low risk","requires_human":false,"evidence":["patch update"]}}"#,
            ),
            stderr: String::new(),
            timed_out: false,
        });
        let client = HermesCliClient::with_runner(
            HermesCliConfig::default_for_bounds(RunBounds::conservative_default()),
            FakeRunner::new(vec![first, second]),
        );
        let mut request = risk_request();
        request.max_attempts = 2;

        let result = client.ask(&request);
        assert!(result.is_ok());
        let Ok(response) = result else {
            return;
        };

        assert_eq!(response.validated_summary, "low risk");
    }

    fn risk_request() -> HermesRequest {
        HermesRequest {
            purpose: HermesPurpose::AssessUpdateRisk,
            prompt: String::from("assess serde update"),
            context: String::from("serde 1.0 to 2.0"),
            response_schema: String::from("RiskAssessment"),
            max_context_bytes: 1024,
            max_attempts: 1,
        }
    }
}
