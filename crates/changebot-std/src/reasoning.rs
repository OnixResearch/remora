use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::thread::{JoinHandle, sleep, spawn};
use std::time::{Duration, Instant};

use changebot_core::{
    ChangeRequestDescriptionResponse, CheckRepairResponse, Error, ExtractionClassificationResponse,
    HermesPurpose, HermesRequest, HermesResponse as TypedHermesResponse, HermesReviewResponse,
    RadarCorrelationClassificationResponse, ReleaseNoteSynthesisResponse, Result,
    RiskAssessmentResponse, RunBounds, SuggestedPatchResponse,
    TigerstyleFindingClassificationResponse, validate_hermes_response,
};

use crate::shell::{ReasoningClient, ReasoningResponse};

const MAX_REASONING_BINARY_BYTES: usize = 256;
const MAX_REASONING_ARG_BYTES: usize = 512;
const MAX_REASONING_ATTEMPTS: u32 = 4;
const MAX_REASONING_TIMEOUT_SECS: u64 = 600;
const MAX_REASONING_STATIC_ARGS: usize = 8;
const MAX_REASONING_PROMPT_ARG_BYTES: u32 = 1024 * 1024;
const POLL_INTERVAL_MS: u64 = 25;
const HERMES_ONESHOT_STDIN_BRIDGE: &str = "prompt=$(cat); exec \"$0\" --oneshot \"$prompt\" \"$@\"";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReasoningCliProfile {
    Hermes,
    Clankers,
}

impl ReasoningCliProfile {
    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "hermes" if cfg!(feature = "hermes") => Ok(Self::Hermes),
            "clankers" if cfg!(feature = "clankers") => Ok(Self::Clankers),
            "hermes" | "clankers" => Err(Error::InvalidPolicy {
                field: "reasoning_cli.cli",
                reason: format!(
                    "cli `{value}` is not enabled; enabled cli profiles: {}",
                    enabled_reasoning_profiles()
                ),
            }),
            _ => Err(Error::InvalidPolicy {
                field: "reasoning_cli.cli",
                reason: format!(
                    "cli must be one of enabled profiles: {}",
                    enabled_reasoning_profiles()
                ),
            }),
        }
    }

    pub fn command_template(self) -> ReasoningCommandTemplate {
        match self {
            Self::Hermes => ReasoningCommandTemplate {
                name: "hermes",
                prompt_prefix_args: Vec::new(),
                prompt_suffix_args: Vec::new(),
                prompt_delivery: ReasoningPromptDelivery::StdinToHermesOneshotBridge,
                model_flag: Some("--model"),
                provider_flag: Some("--provider"),
                tools_flag: Some("--toolsets"),
                default_tools: None,
            },
            Self::Clankers => ReasoningCommandTemplate {
                name: "clankers",
                prompt_prefix_args: vec![String::from("--stdin")],
                prompt_suffix_args: vec![
                    String::from("--mode"),
                    String::from("plain"),
                    String::from("--no-daemon"),
                ],
                prompt_delivery: ReasoningPromptDelivery::Stdin,
                model_flag: Some("--model"),
                provider_flag: Some("--provider"),
                tools_flag: Some("--tools"),
                default_tools: Some("none"),
            },
        }
    }
}

fn enabled_reasoning_profiles() -> &'static str {
    match (cfg!(feature = "clankers"), cfg!(feature = "hermes")) {
        (true, true) => "clankers, hermes",
        (true, false) => "clankers",
        (false, true) => "hermes",
        (false, false) => "none",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReasoningPromptDelivery {
    Stdin,
    StdinToHermesOneshotBridge,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReasoningCommandTemplate {
    pub name: &'static str,
    pub prompt_prefix_args: Vec<String>,
    pub prompt_suffix_args: Vec<String>,
    pub prompt_delivery: ReasoningPromptDelivery,
    pub model_flag: Option<&'static str>,
    pub provider_flag: Option<&'static str>,
    pub tools_flag: Option<&'static str>,
    pub default_tools: Option<&'static str>,
}

impl ReasoningCommandTemplate {
    pub fn build_args(
        &self,
        model: Option<&str>,
        provider: Option<&str>,
        tools: Option<&str>,
        prompt: Option<&str>,
    ) -> Result<Vec<String>> {
        self.validate()?;
        let mut args = Vec::new();
        args.extend(self.prompt_prefix_args.iter().cloned());
        if matches!(self.prompt_delivery, ReasoningPromptDelivery::Stdin) && prompt.is_none() {
            return Err(Error::InvalidPolicy {
                field: "reasoning_cli.prompt_stdin",
                reason: String::from("template requires prompt stdin"),
            });
        }
        args.extend(self.prompt_suffix_args.iter().cloned());
        push_optional_flagged_arg(
            &mut args,
            self.model_flag,
            "reasoning_cli.model_flag",
            model,
        )?;
        push_optional_flagged_arg(
            &mut args,
            self.provider_flag,
            "reasoning_cli.provider_flag",
            provider,
        )?;
        let effective_tools = tools.or(self.default_tools);
        push_optional_flagged_arg(
            &mut args,
            self.tools_flag,
            "reasoning_cli.tools_flag",
            effective_tools,
        )?;
        Ok(args)
    }

    pub fn validate(&self) -> Result<()> {
        validate_non_empty("reasoning_cli.template", self.name)?;
        validate_static_args("reasoning_cli.prompt_prefix_args", &self.prompt_prefix_args)?;
        validate_static_args("reasoning_cli.prompt_suffix_args", &self.prompt_suffix_args)?;
        validate_optional_arg("reasoning_cli.model_flag", self.model_flag)?;
        validate_optional_arg("reasoning_cli.provider_flag", self.provider_flag)?;
        validate_optional_arg("reasoning_cli.tools_flag", self.tools_flag)?;
        validate_optional_arg("reasoning_cli.default_tools", self.default_tools)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReasoningCliConfig {
    pub binary: String,
    pub command_template: ReasoningCommandTemplate,
    pub model: Option<String>,
    pub provider: Option<String>,
    pub toolsets: Option<String>,
    pub timeout_secs: u64,
    pub max_stdout_bytes: u32,
    pub max_stderr_bytes: u32,
    pub bounds: RunBounds,
}

impl ReasoningCliConfig {
    pub fn default_for_bounds(bounds: RunBounds) -> Self {
        let (binary, command_template) = default_reasoning_cli_template();
        Self {
            binary,
            command_template,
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
        validate_non_empty("reasoning_cli.binary", &self.binary)?;
        validate_text_bytes(
            "reasoning_cli.binary_bytes",
            &self.binary,
            bounded_usize_to_u32(MAX_REASONING_BINARY_BYTES),
        )?;
        self.command_template.validate()?;
        validate_optional_arg("reasoning_cli.model", self.model.as_deref())?;
        validate_optional_arg("reasoning_cli.provider", self.provider.as_deref())?;
        validate_optional_arg("reasoning_cli.toolsets", self.toolsets.as_deref())?;
        if self.timeout_secs == 0 || self.timeout_secs > MAX_REASONING_TIMEOUT_SECS {
            return Err(Error::InvalidPolicy {
                field: "reasoning_cli.timeout_secs",
                reason: format!(
                    "timeout must be between 1 and {MAX_REASONING_TIMEOUT_SECS} seconds"
                ),
            });
        }
        validate_positive("reasoning_cli.max_stdout_bytes", self.max_stdout_bytes)?;
        validate_positive("reasoning_cli.max_stderr_bytes", self.max_stderr_bytes)?;
        self.bounds.validate()
    }
}

fn default_reasoning_cli_template() -> (String, ReasoningCommandTemplate) {
    if cfg!(feature = "clankers") {
        return (
            String::from("clankers"),
            ReasoningCliProfile::Clankers.command_template(),
        );
    }
    if cfg!(feature = "hermes") {
        return (
            String::from("hermes"),
            ReasoningCliProfile::Hermes.command_template(),
        );
    }
    (
        String::from("reasoning-disabled"),
        ReasoningCommandTemplate {
            name: "reasoning-disabled",
            prompt_prefix_args: Vec::new(),
            prompt_suffix_args: Vec::new(),
            prompt_delivery: ReasoningPromptDelivery::Stdin,
            model_flag: None,
            provider_flag: None,
            tools_flag: None,
            default_tools: None,
        },
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReasoningCommandInvocation {
    pub program: String,
    pub args: Vec<String>,
    pub stdin: String,
    pub timeout_secs: u64,
    pub max_stdout_bytes: u32,
    pub max_stderr_bytes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReasoningCommandOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
}

pub trait ReasoningCommandRunner {
    fn run(&self, invocation: &ReasoningCommandInvocation) -> Result<ReasoningCommandOutput>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct StdReasoningCommandRunner;

impl ReasoningCommandRunner for StdReasoningCommandRunner {
    fn run(&self, invocation: &ReasoningCommandInvocation) -> Result<ReasoningCommandOutput> {
        run_command_with_bounded_output(invocation)
    }
}

pub struct ReasoningCliClient<R> {
    config: ReasoningCliConfig,
    runner: R,
}

impl ReasoningCliClient<StdReasoningCommandRunner> {
    pub fn new(config: ReasoningCliConfig) -> Self {
        Self {
            config,
            runner: StdReasoningCommandRunner,
        }
    }
}

impl<R> ReasoningCliClient<R> {
    pub fn with_runner(config: ReasoningCliConfig, runner: R) -> Self {
        Self { config, runner }
    }

    pub fn command_template_name(&self) -> &'static str {
        self.config.command_template.name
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
        if request.max_attempts == 0 || request.max_attempts > MAX_REASONING_ATTEMPTS {
            return Err(Error::InvalidPolicy {
                field: "hermes_request.max_attempts",
                reason: format!("attempts must be between 1 and {MAX_REASONING_ATTEMPTS}"),
            });
        }
        Ok(())
    }
}

impl<R: ReasoningCommandRunner> ReasoningClient for ReasoningCliClient<R> {
    fn ask(&self, request: &HermesRequest) -> Result<ReasoningResponse> {
        self.validate_request(request)?;
        let prompt = build_reasoning_prompt(request)?;
        let mut last_error = None;
        for _attempt in 0..request.max_attempts {
            let invocation = self.build_invocation(&prompt)?;
            match self.runner.run(&invocation) {
                Ok(output) => match validate_command_output(request, output, self.config.bounds) {
                    Ok(response) => return Ok(response),
                    Err(error) => last_error = Some(error),
                },
                Err(error) => last_error = Some(error),
            }
        }
        Err(last_error.unwrap_or_else(|| Error::InvalidPolicy {
            field: "reasoning_cli.attempts",
            reason: String::from("Hermes request was not attempted"),
        }))
    }
}

impl<R> ReasoningCliClient<R> {
    fn build_invocation(&self, prompt: &str) -> Result<ReasoningCommandInvocation> {
        let template = &self.config.command_template;
        let template_args = template.build_args(
            self.config.model.as_deref(),
            self.config.provider.as_deref(),
            self.config.toolsets.as_deref(),
            Some(prompt),
        )?;
        validate_text_bytes(
            "reasoning_cli.prompt_stdin_bytes",
            prompt,
            MAX_REASONING_PROMPT_ARG_BYTES,
        )?;
        let (program, args) = match template.prompt_delivery {
            ReasoningPromptDelivery::Stdin => (self.config.binary.clone(), template_args),
            ReasoningPromptDelivery::StdinToHermesOneshotBridge => {
                let mut args = Vec::with_capacity(template_args.len().saturating_add(3));
                args.push(String::from("-c"));
                args.push(String::from(HERMES_ONESHOT_STDIN_BRIDGE));
                args.push(self.config.binary.clone());
                args.extend(template_args);
                (String::from("sh"), args)
            }
        };
        let stdin = match template.prompt_delivery {
            ReasoningPromptDelivery::Stdin
            | ReasoningPromptDelivery::StdinToHermesOneshotBridge => prompt.to_owned(),
        };
        Ok(ReasoningCommandInvocation {
            program,
            args,
            stdin,
            timeout_secs: self.config.timeout_secs,
            max_stdout_bytes: self.config.max_stdout_bytes,
            max_stderr_bytes: self.config.max_stderr_bytes,
        })
    }
}

fn build_reasoning_prompt(request: &HermesRequest) -> Result<String> {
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
        "reasoning_cli.prompt_bytes",
        &prompt,
        request.max_context_bytes.saturating_add(16 * 1024),
    )?;
    Ok(prompt)
}

fn validate_command_output(
    request: &HermesRequest,
    output: ReasoningCommandOutput,
    bounds: RunBounds,
) -> Result<ReasoningResponse> {
    if output.timed_out {
        return Err(Error::InvalidPolicy {
            field: "reasoning_cli.timeout",
            reason: String::from("Hermes command timed out"),
        });
    }
    if output.exit_code != 0 {
        return Err(Error::InvalidPolicy {
            field: "reasoning_cli.exit_code",
            reason: format!("Hermes command exited with {}", output.exit_code),
        });
    }
    validate_text_bytes(
        "reasoning_cli.stdout_bytes",
        &output.stdout,
        bounded_usize_to_u32(output.stdout.len()).min(bounds.max_generated_diff_bytes),
    )?;
    let typed_response = parse_typed_response(request, output.stdout.trim())?;
    validate_hermes_response(request.purpose, &typed_response, bounds)?;
    let validated_summary = summarize_typed_response(&typed_response);
    Ok(ReasoningResponse {
        raw_response: output.stdout,
        validated_summary,
        typed_response,
    })
}

fn parse_typed_response(request: &HermesRequest, stdout: &str) -> Result<TypedHermesResponse> {
    match serde_json::from_str(stdout) {
        Ok(response) => Ok(response),
        Err(tagged_error) => parse_purpose_response(request.purpose, stdout).map_err(|inner_error| {
            Error::InvalidPolicy {
                field: "reasoning_cli.stdout_json",
                reason: format!(
                    "Hermes output was not valid typed JSON: {tagged_error}; purpose-shaped fallback also failed: {inner_error}"
                ),
            }
        }),
    }
}

fn parse_purpose_response(
    purpose: HermesPurpose,
    stdout: &str,
) -> core::result::Result<TypedHermesResponse, serde_json::Error> {
    match purpose {
        HermesPurpose::AssessUpdateRisk => serde_json::from_str::<RiskAssessmentResponse>(stdout)
            .map(TypedHermesResponse::RiskAssessment),
        HermesPurpose::SynthesizeReleaseNotes => {
            serde_json::from_str::<ReleaseNoteSynthesisResponse>(stdout)
                .map(TypedHermesResponse::ReleaseNoteSynthesis)
        }
        HermesPurpose::ReviewDiff => serde_json::from_str::<HermesReviewResponse>(stdout)
            .map(TypedHermesResponse::DiffReview),
        HermesPurpose::ExplainCheckFailure | HermesPurpose::RepairFailingChecks => {
            serde_json::from_str::<CheckRepairResponse>(stdout)
                .map(TypedHermesResponse::CheckRepair)
        }
        HermesPurpose::SuggestPatch => serde_json::from_str::<SuggestedPatchResponse>(stdout)
            .map(TypedHermesResponse::SuggestedPatch),
        HermesPurpose::DraftChangeRequestDescription => {
            serde_json::from_str::<ChangeRequestDescriptionResponse>(stdout)
                .map(TypedHermesResponse::ChangeRequestDescription)
        }
        HermesPurpose::ClassifyExtractionCandidate => {
            serde_json::from_str::<ExtractionClassificationResponse>(stdout)
                .map(TypedHermesResponse::ExtractionClassification)
        }
        HermesPurpose::ClassifyTigerstyleFinding => {
            serde_json::from_str::<TigerstyleFindingClassificationResponse>(stdout)
                .map(TypedHermesResponse::TigerstyleFindingClassification)
        }
        HermesPurpose::ClassifyRadarCorrelationCandidate => {
            serde_json::from_str::<RadarCorrelationClassificationResponse>(stdout)
                .map(TypedHermesResponse::RadarCorrelationClassification)
        }
    }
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
        TypedHermesResponse::ExtractionClassification(response) => response.summary.clone(),
        TypedHermesResponse::TigerstyleFindingClassification(response) => response.summary.clone(),
        TypedHermesResponse::RadarCorrelationClassification(response) => {
            response.priority_reason.clone()
        }
    }
}

fn run_command_with_bounded_output(
    invocation: &ReasoningCommandInvocation,
) -> Result<ReasoningCommandOutput> {
    let mut child = Command::new(&invocation.program)
        .args(&invocation.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| Error::InvalidPolicy {
            field: "reasoning_cli.spawn",
            reason: format!("failed to spawn Hermes command: {error}"),
        })?;

    let mut stdin = child.stdin.take().ok_or_else(|| Error::InvalidPolicy {
        field: "reasoning_cli.stdin",
        reason: String::from("failed to open command stdin"),
    })?;
    stdin
        .write_all(invocation.stdin.as_bytes())
        .and_then(|()| stdin.flush())
        .map_err(|error| Error::InvalidPolicy {
            field: "reasoning_cli.stdin",
            reason: format!("failed to write prompt to command stdin: {error}"),
        })?;
    drop(stdin);

    let stdout = child.stdout.take().ok_or_else(|| Error::InvalidPolicy {
        field: "reasoning_cli.stdout",
        reason: String::from("failed to open command stdout"),
    })?;
    let stderr = child.stderr.take().ok_or_else(|| Error::InvalidPolicy {
        field: "reasoning_cli.stderr",
        reason: String::from("failed to open command stderr"),
    })?;
    let stdout_reader = spawn_bounded_reader(
        "reasoning_cli.stdout_bytes",
        stdout,
        invocation.max_stdout_bytes,
    );
    let stderr_reader = spawn_bounded_reader(
        "reasoning_cli.stderr_bytes",
        stderr,
        invocation.max_stderr_bytes,
    );

    let deadline = Instant::now() + Duration::from_secs(invocation.timeout_secs);
    let mut timed_out = false;
    let status = loop {
        match child.try_wait().map_err(|error| Error::InvalidPolicy {
            field: "reasoning_cli.wait",
            reason: format!("failed to wait for Hermes command: {error}"),
        })? {
            Some(status) => break status,
            None if Instant::now() >= deadline => {
                timed_out = true;
                let _ = child.kill();
                let status = child.wait().map_err(|error| Error::InvalidPolicy {
                    field: "reasoning_cli.wait",
                    reason: format!("failed to wait for killed Hermes command: {error}"),
                })?;
                break status;
            }
            None => sleep(Duration::from_millis(POLL_INTERVAL_MS)),
        }
    };

    let stdout = join_reader("reasoning_cli.stdout_reader", stdout_reader)?;
    let stderr = join_reader("reasoning_cli.stderr_reader", stderr_reader)?;
    Ok(ReasoningCommandOutput {
        exit_code: status.code().unwrap_or(-1),
        stdout,
        stderr,
        timed_out,
    })
}

fn spawn_bounded_reader<R>(
    field: &'static str,
    reader: R,
    max_bytes: u32,
) -> JoinHandle<Result<String>>
where
    R: Read + Send + 'static,
{
    spawn(move || read_bounded_stream(field, reader, max_bytes))
}

fn join_reader(field: &'static str, handle: JoinHandle<Result<String>>) -> Result<String> {
    handle.join().map_err(|_| Error::InvalidPolicy {
        field,
        reason: String::from("command output reader panicked"),
    })?
}

fn read_bounded_stream<R: Read>(
    field: &'static str,
    mut reader: R,
    max_bytes: u32,
) -> Result<String> {
    let mut bytes = Vec::new();
    let limit = usize::try_from(max_bytes).unwrap_or(usize::MAX);
    reader
        .by_ref()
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
        validate_text_bytes(field, value, bounded_usize_to_u32(MAX_REASONING_ARG_BYTES))?;
    }
    Ok(())
}

fn validate_static_args(field: &'static str, args: &[String]) -> Result<()> {
    if args.len() > MAX_REASONING_STATIC_ARGS {
        return Err(Error::BoundExceeded {
            field,
            actual: bounded_usize_to_u32(args.len()),
            max: bounded_usize_to_u32(MAX_REASONING_STATIC_ARGS),
        });
    }
    for arg in args {
        validate_non_empty(field, arg)?;
        validate_text_bytes(field, arg, bounded_usize_to_u32(MAX_REASONING_ARG_BYTES))?;
    }
    Ok(())
}

fn push_optional_flagged_arg(
    args: &mut Vec<String>,
    flag: Option<&'static str>,
    field: &'static str,
    value: Option<&str>,
) -> Result<()> {
    let Some(value) = value else {
        return Ok(());
    };
    let Some(flag) = flag else {
        return Err(Error::InvalidPolicy {
            field,
            reason: String::from("template does not support this option"),
        });
    };
    validate_optional_arg(field, Some(flag))?;
    validate_optional_arg(field, Some(value))?;
    args.push(flag.to_owned());
    args.push(value.to_owned());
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
        outputs: RefCell<Vec<Result<ReasoningCommandOutput>>>,
        invocations: RefCell<Vec<ReasoningCommandInvocation>>,
    }

    impl FakeRunner {
        fn new(outputs: Vec<Result<ReasoningCommandOutput>>) -> Self {
            Self {
                outputs: RefCell::new(outputs),
                invocations: RefCell::new(Vec::new()),
            }
        }
    }

    impl ReasoningCommandRunner for FakeRunner {
        fn run(&self, invocation: &ReasoningCommandInvocation) -> Result<ReasoningCommandOutput> {
            self.invocations.borrow_mut().push(invocation.clone());
            self.outputs.borrow_mut().remove(0)
        }
    }

    #[test]
    fn reasoning_cli_client_validates_typed_risk_response() {
        let output = ReasoningCommandOutput {
            exit_code: 0,
            stdout: String::from(
                r#"{"RiskAssessment":{"risk":"High","summary":"major migration","requires_human":true,"evidence":["major update"]}}"#,
            ),
            stderr: String::new(),
            timed_out: false,
        };
        let runner = FakeRunner::new(vec![Ok(output)]);
        let client = ReasoningCliClient::with_runner(
            ReasoningCliConfig::default_for_bounds(RunBounds::conservative_default()),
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
    fn reasoning_cli_client_rejects_malformed_json() {
        let output = ReasoningCommandOutput {
            exit_code: 0,
            stdout: String::from("not json"),
            stderr: String::new(),
            timed_out: false,
        };
        let client = ReasoningCliClient::with_runner(
            ReasoningCliConfig::default_for_bounds(RunBounds::conservative_default()),
            FakeRunner::new(vec![Ok(output)]),
        );

        assert!(matches!(
            client.ask(&risk_request()),
            Err(Error::InvalidPolicy {
                field: "reasoning_cli.stdout_json",
                ..
            })
        ));
    }

    #[test]
    fn reasoning_cli_client_rejects_mismatched_response_variant() {
        let output = ReasoningCommandOutput {
            exit_code: 0,
            stdout: String::from(
                r#"{"ReleaseNoteSynthesis":{"summary":"notes","notable_changes":["change"],"breaking_changes":[],"source_count":1}}"#,
            ),
            stderr: String::new(),
            timed_out: false,
        };
        let client = ReasoningCliClient::with_runner(
            ReasoningCliConfig::default_for_bounds(RunBounds::conservative_default()),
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
    fn reasoning_cli_client_accepts_purpose_shaped_review_response() {
        let output = ReasoningCommandOutput {
            exit_code: 0,
            stdout: String::from(
                r#"{"findings":[],"summary":"lockfile-only update is clean","suggested_patches":[]}"#,
            ),
            stderr: String::new(),
            timed_out: false,
        };
        let client = ReasoningCliClient::with_runner(
            ReasoningCliConfig::default_for_bounds(RunBounds::conservative_default()),
            FakeRunner::new(vec![Ok(output)]),
        );

        let result = client.ask(&review_request());
        assert!(result.is_ok());
        let Ok(response) = result else {
            return;
        };

        assert_eq!(response.validated_summary, "lockfile-only update is clean");
        assert!(matches!(
            response.typed_response,
            TypedHermesResponse::DiffReview(HermesReviewResponse { .. })
        ));
    }

    #[test]
    fn reasoning_cli_client_rejects_oversized_context_before_spawn() {
        let client = ReasoningCliClient::with_runner(
            ReasoningCliConfig::default_for_bounds(RunBounds::conservative_default()),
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
    fn reasoning_cli_client_retries_bounded_attempts() {
        let first = Err(Error::InvalidPolicy {
            field: "reasoning_cli.spawn",
            reason: String::from("transient"),
        });
        let second = Ok(ReasoningCommandOutput {
            exit_code: 0,
            stdout: String::from(
                r#"{"RiskAssessment":{"risk":"Low","summary":"low risk","requires_human":false,"evidence":["patch update"]}}"#,
            ),
            stderr: String::new(),
            timed_out: false,
        });
        let client = ReasoningCliClient::with_runner(
            ReasoningCliConfig::default_for_bounds(RunBounds::conservative_default()),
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

    #[test]
    fn reasoning_command_template_builds_hermes_shape_without_client_hardcoding() -> Result<()> {
        let template = ReasoningCliProfile::Hermes.command_template();
        let args = template.build_args(
            Some("model-a"),
            Some("provider-a"),
            Some("web"),
            Some("json only"),
        )?;

        assert_eq!(
            args,
            vec![
                String::from("--model"),
                String::from("model-a"),
                String::from("--provider"),
                String::from("provider-a"),
                String::from("--toolsets"),
                String::from("web"),
            ]
        );
        Ok(())
    }

    #[test]
    fn reasoning_command_template_builds_clankers_shape_without_client_hardcoding() -> Result<()> {
        let template = ReasoningCliProfile::Clankers.command_template();
        let args =
            template.build_args(Some("model-a"), Some("provider-a"), None, Some("json only"))?;

        assert_eq!(
            args,
            vec![
                String::from("--stdin"),
                String::from("--mode"),
                String::from("plain"),
                String::from("--no-daemon"),
                String::from("--model"),
                String::from("model-a"),
                String::from("--provider"),
                String::from("provider-a"),
                String::from("--tools"),
                String::from("none"),
            ]
        );
        Ok(())
    }

    #[test]
    fn clankers_template_allows_explicit_tool_override_without_duplicate_default() -> Result<()> {
        let template = ReasoningCliProfile::Clankers.command_template();
        let args = template.build_args(None, None, Some("search"), Some("json only"))?;

        let tool_flag_count = args.iter().filter(|arg| arg.as_str() == "--tools").count();
        assert_eq!(tool_flag_count, 1);
        assert!(args.windows(2).any(|window| {
            window.first().map(String::as_str) == Some("--tools")
                && window.get(1).map(String::as_str) == Some("search")
        }));
        assert!(!args.iter().any(|arg| arg == "none"));
        Ok(())
    }

    #[test]
    fn clankers_client_invocation_uses_configured_binary_and_template() -> Result<()> {
        let mut config = ReasoningCliConfig::default_for_bounds(RunBounds::conservative_default());
        config.binary = String::from("./clankers");
        config.command_template = ReasoningCliProfile::Clankers.command_template();
        let client = ReasoningCliClient::with_runner(config, FakeRunner::new(Vec::new()));

        let invocation = client.build_invocation("json only")?;

        assert_eq!(invocation.program, "./clankers");
        assert_eq!(invocation.stdin, "json only");
        assert_eq!(invocation.args.first().map(String::as_str), Some("--stdin"));
        assert!(invocation.args.iter().any(|arg| arg == "--no-daemon"));
        assert!(!invocation.args.iter().any(|arg| arg == "json only"));
        Ok(())
    }

    #[test]
    fn hermes_client_invocation_bridges_stdin_to_oneshot_without_changebot_argv_prompt()
    -> Result<()> {
        let mut config = ReasoningCliConfig::default_for_bounds(RunBounds::conservative_default());
        config.binary = String::from("hermes");
        config.command_template = ReasoningCliProfile::Hermes.command_template();
        let client = ReasoningCliClient::with_runner(config, FakeRunner::new(Vec::new()));

        let invocation = client.build_invocation("json only")?;

        assert_eq!(invocation.program, "sh");
        assert_eq!(invocation.stdin, "json only");
        assert_eq!(invocation.args.first().map(String::as_str), Some("-c"));
        assert!(
            invocation
                .args
                .iter()
                .any(|arg| arg == HERMES_ONESHOT_STDIN_BRIDGE)
        );
        assert!(invocation.args.iter().any(|arg| arg == "hermes"));
        assert!(!invocation.args.iter().any(|arg| arg == "json only"));
        Ok(())
    }

    #[test]
    fn std_runner_writes_prompt_to_stdin_not_argv() -> Result<()> {
        let output = run_command_with_bounded_output(&ReasoningCommandInvocation {
            program: String::from("cat"),
            args: Vec::new(),
            stdin: String::from("secret prompt"),
            timeout_secs: 5,
            max_stdout_bytes: 128,
            max_stderr_bytes: 128,
        })?;

        assert_eq!(output.stdout, "secret prompt");
        assert_eq!(output.stderr, "");
        assert!(!output.timed_out);
        Ok(())
    }

    #[test]
    fn reasoning_cli_profile_rejects_unknown_dialect_before_spawn() {
        assert!(matches!(
            ReasoningCliProfile::parse("assistant-x"),
            Err(Error::InvalidPolicy {
                field: "reasoning_cli.cli",
                ..
            })
        ));
    }

    #[test]
    #[cfg(feature = "clankers")]
    fn default_reasoning_cli_config_uses_clankers_when_enabled() {
        let config = ReasoningCliConfig::default_for_bounds(RunBounds::conservative_default());

        assert_eq!(config.binary, "clankers");
        assert_eq!(config.command_template.name, "clankers");
    }

    #[test]
    #[cfg(all(feature = "clankers", not(feature = "hermes")))]
    fn reasoning_cli_profile_rejects_disabled_hermes_before_spawn() {
        assert!(matches!(
            ReasoningCliProfile::parse("hermes"),
            Err(Error::InvalidPolicy {
                field: "reasoning_cli.cli",
                ..
            })
        ));
    }

    #[test]
    #[cfg(all(feature = "hermes", not(feature = "clankers")))]
    fn reasoning_cli_profile_rejects_disabled_clankers_before_spawn() {
        assert!(matches!(
            ReasoningCliProfile::parse("clankers"),
            Err(Error::InvalidPolicy {
                field: "reasoning_cli.cli",
                ..
            })
        ));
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

    fn review_request() -> HermesRequest {
        HermesRequest {
            purpose: HermesPurpose::ReviewDiff,
            prompt: String::from("review the diff"),
            context: String::from("diff --git a/Cargo.lock b/Cargo.lock"),
            response_schema: String::from("DiffReview"),
            max_context_bytes: 1024,
            max_attempts: 1,
        }
    }
}
