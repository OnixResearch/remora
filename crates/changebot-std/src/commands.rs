use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use changebot_core::{
    ChangeRequestDraft, Ecosystem, Effect, Error, Result, UpdateCandidate, UpdateKind,
};
use serde::{Deserialize, Serialize};
use toml_edit::{DocumentMut, Item};

use crate::cargo::{CargoDiscoveryLimits, CargoManifestDiscovery};

const MAX_CARGO_MAJOR_MANIFEST_COMMANDS: u32 = 32;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutableEffectPlan {
    pub effect_index: u32,
    pub effect_kind: String,
    pub commands: Vec<ExecutableCommand>,
    pub deferred_reason: Option<String>,
    pub change_request_draft: Option<ChangeRequestDraft>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutableCommand {
    pub program: String,
    pub args: Vec<String>,
    pub working_directory: String,
    pub description: String,
    pub mutates_workspace: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandExecutionPlan {
    pub preflight: WorkspacePreflightReport,
    pub setup_commands: Vec<ExecutableCommand>,
    pub effects: Vec<ExecutableEffectPlan>,
    pub cleanup_commands: Vec<ExecutableCommand>,
    pub isolation: Option<GitWorktreeIsolationPlan>,
    pub git_push: Option<GitPushPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspacePreflightReport {
    pub status: PreflightStatus,
    pub root: String,
    pub command_count: u32,
    pub mutating_command_count: u32,
    pub checks: Vec<WorkspacePreflightCheck>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreflightStatus {
    Ready,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreflightCheckStatus {
    Pass,
    Fail,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspacePreflightCheck {
    pub name: String,
    pub status: PreflightCheckStatus,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitWorktreeIsolationPlan {
    pub source_root: String,
    pub worktree_root: String,
    pub base_ref: String,
    pub cleanup_on_completion: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitWorktreeIsolationRequest {
    pub worktree_root: PathBuf,
    pub base_ref: String,
    pub cleanup_on_completion: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitPushPlan {
    pub remote: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitPushRequest {
    pub remote: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandExecutionResult {
    pub command: ExecutableCommand,
    pub status: CommandExecutionStatus,
    pub exit_code: Option<i32>,
    pub stdout_bytes: u32,
    pub stderr_bytes: u32,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandExecutionStatus {
    NotStarted,
    Succeeded,
    Failed,
    TimedOut,
    OutputExceeded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandExecutionPhase {
    Setup,
    Effect,
    Cleanup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandExecutionRunStatus {
    Succeeded,
    Blocked,
    Failed,
    CleanupFailed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhasedCommandExecutionResult {
    pub phase: CommandExecutionPhase,
    pub effect_index: Option<u32>,
    pub result: CommandExecutionResult,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandExecutionReport {
    pub status: CommandExecutionRunStatus,
    pub preflight: WorkspacePreflightReport,
    pub results: Vec<PhasedCommandExecutionResult>,
    pub workspace_summary: Option<WorkspaceMutationSummary>,
    pub prepared_commit: Option<PreparedGitCommit>,
    pub change_request_drafts: Vec<PreparedChangeRequestDraft>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreparedChangeRequestDraft {
    pub effect_index: u32,
    pub title: String,
    pub body: String,
    pub branch_name: String,
    pub mode: changebot_core::PublicationMode,
    pub changed_file_count: u32,
    pub changed_files: Vec<String>,
    pub diff_stat: String,
    pub diff_stat_bytes: u32,
    pub commit_id: Option<String>,
    pub prepared_branch_name: Option<String>,
    pub pushed_ref: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreparedGitCommit {
    pub branch_name: String,
    pub commit_id: String,
    pub subject: String,
    pub committed_file_count: u32,
    pub pushed_ref: Option<PreparedGitPush>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreparedGitPush {
    pub remote: String,
    pub ref_name: String,
    pub commit_id: String,
    pub stdout_bytes: u32,
    pub stderr_bytes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceMutationSummary {
    pub root: String,
    pub changed_file_count: u32,
    pub changed_files: Vec<String>,
    pub diff_stat: String,
    pub diff_stat_bytes: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandRunnerLimits {
    pub max_commands: u32,
    pub max_stdout_bytes: u32,
    pub max_stderr_bytes: u32,
    pub timeout_ms: u64,
}

impl CommandRunnerLimits {
    pub const fn conservative_default() -> Self {
        Self {
            max_commands: 128,
            max_stdout_bytes: 64 * 1024,
            max_stderr_bytes: 64 * 1024,
            timeout_ms: 5 * 60 * 1000,
        }
    }

    fn validate(self) -> Result<()> {
        validate_positive("runner.max_commands", self.max_commands)?;
        validate_positive("runner.max_stdout_bytes", self.max_stdout_bytes)?;
        validate_positive("runner.max_stderr_bytes", self.max_stderr_bytes)?;
        if self.timeout_ms == 0 {
            return Err(Error::InvalidBound {
                field: "runner.timeout_ms",
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutablePlanLimits {
    pub max_effects: u32,
    pub max_updates_per_effect: u32,
    pub max_checks_per_effect: u32,
    pub max_commands: u32,
}

impl ExecutablePlanLimits {
    pub const fn conservative_default() -> Self {
        Self {
            max_effects: 64,
            max_updates_per_effect: 16,
            max_checks_per_effect: 16,
            max_commands: 128,
        }
    }

    fn validate(self) -> Result<()> {
        validate_positive("max_effects", self.max_effects)?;
        validate_positive("max_updates_per_effect", self.max_updates_per_effect)?;
        validate_positive("max_checks_per_effect", self.max_checks_per_effect)?;
        validate_positive("max_commands", self.max_commands)?;
        Ok(())
    }
}

pub fn execute_command_execution_plan(
    plan: &CommandExecutionPlan,
    limits: CommandRunnerLimits,
) -> Result<CommandExecutionReport> {
    limits.validate()?;
    if plan.preflight.status != PreflightStatus::Ready {
        return Ok(CommandExecutionReport {
            status: CommandExecutionRunStatus::Blocked,
            preflight: plan.preflight.clone(),
            results: Vec::new(),
            workspace_summary: None,
            prepared_commit: None,
            change_request_drafts: Vec::new(),
        });
    }

    let capacity =
        usize::try_from(plan.preflight.command_count).map_err(|_error| Error::BoundExceeded {
            field: "command_count",
            actual: u32::MAX,
            max: limits.max_commands,
        })?;
    let mut results = Vec::with_capacity(capacity);
    let mut status = run_command_slice(
        &plan.setup_commands,
        CommandExecutionPhase::Setup,
        None,
        limits,
        &mut results,
    )?;
    if status == CommandExecutionRunStatus::Succeeded {
        status = run_effect_commands(plan, limits, &mut results)?;
    }
    if status != CommandExecutionRunStatus::Succeeded {
        let cleanup_status = run_command_slice(
            &plan.cleanup_commands,
            CommandExecutionPhase::Cleanup,
            None,
            limits,
            &mut results,
        )?;
        if cleanup_status != CommandExecutionRunStatus::Succeeded {
            status = CommandExecutionRunStatus::CleanupFailed;
        }
        return Ok(CommandExecutionReport {
            status,
            preflight: plan.preflight.clone(),
            results,
            workspace_summary: None,
            prepared_commit: None,
            change_request_drafts: Vec::new(),
        });
    }

    let workspace_summary = summarize_execution_workspace(plan, limits)?;
    let prepared_commit =
        match prepare_isolated_git_commit(plan, workspace_summary.as_ref(), limits) {
            Ok(value) => value,
            Err(error) => {
                let _cleanup_status = run_command_slice(
                    &plan.cleanup_commands,
                    CommandExecutionPhase::Cleanup,
                    None,
                    limits,
                    &mut results,
                )?;
                return Err(error);
            }
        };
    let change_request_drafts =
        prepare_change_request_drafts(plan, workspace_summary.as_ref(), prepared_commit.as_ref())?;
    status = run_command_slice(
        &plan.cleanup_commands,
        CommandExecutionPhase::Cleanup,
        None,
        limits,
        &mut results,
    )?;
    Ok(CommandExecutionReport {
        status,
        preflight: plan.preflight.clone(),
        results,
        workspace_summary,
        prepared_commit,
        change_request_drafts,
    })
}

fn prepare_change_request_drafts(
    plan: &CommandExecutionPlan,
    summary: Option<&WorkspaceMutationSummary>,
    prepared_commit: Option<&PreparedGitCommit>,
) -> Result<Vec<PreparedChangeRequestDraft>> {
    let mut drafts = Vec::new();
    for effect in &plan.effects {
        let Some(draft) = &effect.change_request_draft else {
            continue;
        };
        validate_non_empty("change_request.title", &draft.title)?;
        validate_non_empty("change_request.body", &draft.body)?;
        validate_non_empty("change_request.branch_name", &draft.branch_name)?;
        let (changed_file_count, changed_files, diff_stat, diff_stat_bytes) = match summary {
            Some(value) => (
                value.changed_file_count,
                value.changed_files.clone(),
                value.diff_stat.clone(),
                value.diff_stat_bytes,
            ),
            None => (0, Vec::new(), String::new(), 0),
        };
        drafts.push(PreparedChangeRequestDraft {
            effect_index: effect.effect_index,
            title: draft.title.clone(),
            body: change_request_body_with_evidence(draft, summary),
            branch_name: draft.branch_name.clone(),
            mode: draft.mode,
            changed_file_count,
            changed_files,
            diff_stat,
            diff_stat_bytes,
            commit_id: prepared_commit.map(|commit| commit.commit_id.clone()),
            prepared_branch_name: prepared_commit.map(|commit| commit.branch_name.clone()),
            pushed_ref: prepared_commit
                .and_then(|commit| commit.pushed_ref.as_ref())
                .map(|push| push.ref_name.clone()),
        });
    }
    Ok(drafts)
}

fn prepare_isolated_git_commit(
    plan: &CommandExecutionPlan,
    summary: Option<&WorkspaceMutationSummary>,
    limits: CommandRunnerLimits,
) -> Result<Option<PreparedGitCommit>> {
    let Some(isolation) = &plan.isolation else {
        return Ok(None);
    };
    let Some(summary) = summary else {
        return Ok(None);
    };
    if summary.changed_file_count == 0 {
        return Ok(None);
    }
    if !plan.effects.iter().any(effect_prepares_review_artifact) {
        return Ok(None);
    }
    let branch_name = first_prepared_artifact_branch(plan)?;
    let subject = generated_commit_subject(plan)?;
    let root = Path::new(&isolation.worktree_root);
    validate_existing_root(root)?;
    stage_summary_changed_files(root, &summary.changed_files, limits)?;
    run_git_checked(
        root,
        &[
            "-c",
            "user.name=Changebot",
            "-c",
            "user.email=changebot@example.invalid",
            "commit",
            "-m",
            &subject,
        ],
        limits.max_stderr_bytes,
    )?;
    let commit_id = git_output_text(root, &["rev-parse", "HEAD"], limits.max_stdout_bytes)?;
    let actual_branch =
        git_output_text(root, &["branch", "--show-current"], limits.max_stdout_bytes)?;
    validate_non_empty("prepared_commit.commit_id", commit_id.trim())?;
    validate_non_empty("prepared_commit.branch_name", actual_branch.trim())?;
    if actual_branch.trim() != branch_name {
        return Err(Error::InvalidPolicy {
            field: "prepared_commit.branch_name",
            reason: format!(
                "prepared branch `{}` did not match draft branch `{branch_name}`",
                actual_branch.trim()
            ),
        });
    }
    let pushed_ref = match &plan.git_push {
        Some(push) => Some(push_prepared_git_commit(
            root,
            &push.remote,
            &branch_name,
            commit_id.trim(),
            limits,
        )?),
        None => None,
    };
    Ok(Some(PreparedGitCommit {
        branch_name,
        commit_id: commit_id.trim().to_owned(),
        subject,
        committed_file_count: summary.changed_file_count,
        pushed_ref,
    }))
}

fn push_prepared_git_commit(
    root: &Path,
    remote: &str,
    branch_name: &str,
    commit_id: &str,
    limits: CommandRunnerLimits,
) -> Result<PreparedGitPush> {
    validate_git_remote(remote)?;
    validate_non_empty("prepared_push.branch_name", branch_name)?;
    validate_non_empty("prepared_push.commit_id", commit_id)?;
    let ref_name = format!("refs/heads/{branch_name}");
    let output = Command::new("git")
        .args(["push", remote, &format!("HEAD:{ref_name}")])
        .current_dir(root)
        .output()
        .map_err(|error| Error::InvalidPolicy {
            field: "git.push",
            reason: error.to_string(),
        })?;
    let stdout_bytes = bounded_u32("git_push.stdout_bytes", output.stdout.len())?;
    let stderr_bytes = bounded_u32("git_push.stderr_bytes", output.stderr.len())?;
    if stdout_bytes > limits.max_stdout_bytes || stderr_bytes > limits.max_stderr_bytes {
        return Err(Error::BoundExceeded {
            field: "git_push.output_bytes",
            actual: stdout_bytes.max(stderr_bytes),
            max: limits.max_stdout_bytes.max(limits.max_stderr_bytes),
        });
    }
    if !output.status.success() {
        return Err(Error::InvalidPolicy {
            field: "git.push",
            reason: bounded_output_text(output.stderr, limits.max_stderr_bytes)?
                .trim()
                .to_owned(),
        });
    }
    verify_pushed_git_ref(
        root,
        remote,
        branch_name,
        commit_id,
        limits.max_stdout_bytes,
    )?;
    Ok(PreparedGitPush {
        remote: remote.to_owned(),
        ref_name,
        commit_id: commit_id.to_owned(),
        stdout_bytes,
        stderr_bytes,
    })
}

fn verify_pushed_git_ref(
    root: &Path,
    remote: &str,
    branch_name: &str,
    commit_id: &str,
    max_stdout_bytes: u32,
) -> Result<()> {
    let output = git_output_text(
        root,
        &["ls-remote", "--heads", remote, branch_name],
        max_stdout_bytes,
    )?;
    let expected_ref = format!("refs/heads/{branch_name}");
    if output.lines().any(|line| {
        line.split_whitespace()
            .eq([commit_id, expected_ref.as_str()])
    }) {
        return Ok(());
    }
    Err(Error::InvalidPolicy {
        field: "git.push.verify_ref",
        reason: "post-push remote ref verification did not find the prepared commit".to_owned(),
    })
}

fn first_prepared_artifact_branch(plan: &CommandExecutionPlan) -> Result<String> {
    let mut branch_name = None;
    for effect in &plan.effects {
        let candidate = prepared_artifact_branch(effect)?;
        let Some(candidate) = candidate else {
            continue;
        };
        if let Some(existing) = &branch_name {
            if existing != &candidate {
                return Err(Error::InvalidPolicy {
                    field: "prepared_artifact.branch_name",
                    reason: "multiple prepared artifact branches in one execution report"
                        .to_owned(),
                });
            }
        } else {
            branch_name = Some(candidate);
        }
    }
    branch_name.ok_or_else(|| Error::InvalidPolicy {
        field: "prepared_artifact.branch_name",
        reason: "missing change request or patch-series branch for commit preparation".to_owned(),
    })
}

fn generated_commit_subject(plan: &CommandExecutionPlan) -> Result<String> {
    for effect in &plan.effects {
        if let Some(draft) = &effect.change_request_draft {
            validate_non_empty("change_request.title", &draft.title)?;
            return Ok(format!("changebot: {}", draft.title));
        }
        if effect.effect_kind == "ProducePatchSeries" {
            let branch_name =
                prepared_artifact_branch(effect)?.ok_or_else(|| Error::InvalidPolicy {
                    field: "patch_series.branch_name",
                    reason: "missing patch-series branch for commit message".to_owned(),
                })?;
            return Ok(format!("changebot: prepare patch series for {branch_name}"));
        }
    }
    Err(Error::InvalidPolicy {
        field: "prepared_artifact.title",
        reason: "missing change request draft or patch series for commit message".to_owned(),
    })
}

fn effect_prepares_review_artifact(effect: &ExecutableEffectPlan) -> bool {
    effect.change_request_draft.is_some() || effect.effect_kind == "ProducePatchSeries"
}

fn prepared_artifact_branch(effect: &ExecutableEffectPlan) -> Result<Option<String>> {
    if let Some(draft) = &effect.change_request_draft {
        validate_non_empty("change_request.branch_name", &draft.branch_name)?;
        return Ok(Some(draft.branch_name.clone()));
    }
    if effect.effect_kind != "ProducePatchSeries" {
        return Ok(None);
    }
    let Some(command) = effect.commands.first() else {
        return Err(Error::InvalidPolicy {
            field: "patch_series.command",
            reason: "missing patch-series command for commit preparation".to_owned(),
        });
    };
    let Some(description) = command.description.strip_prefix("write patch series for `") else {
        return Err(Error::InvalidPolicy {
            field: "patch_series.description",
            reason: "missing patch-series branch evidence".to_owned(),
        });
    };
    let Some(branch_name) = description.strip_suffix('`') else {
        return Err(Error::InvalidPolicy {
            field: "patch_series.description",
            reason: "missing patch-series branch terminator".to_owned(),
        });
    };
    validate_non_empty("patch_series.branch_name", branch_name)?;
    Ok(Some(branch_name.to_owned()))
}

fn stage_summary_changed_files(
    root: &Path,
    changed_files: &[String],
    limits: CommandRunnerLimits,
) -> Result<()> {
    validate_existing_root(root)?;
    if changed_files.is_empty() {
        return Ok(());
    }
    let output = Command::new("git")
        .arg("add")
        .arg("--")
        .args(changed_files)
        .current_dir(root)
        .output()
        .map_err(|error| Error::InvalidPolicy {
            field: "git.add",
            reason: error.to_string(),
        })?;
    if output.status.success() {
        return Ok(());
    }
    Err(Error::InvalidPolicy {
        field: "git.add",
        reason: bounded_output_text(output.stderr, limits.max_stderr_bytes)?
            .trim()
            .to_owned(),
    })
}

fn run_git_checked(root: &Path, args: &[&str], max_stderr_bytes: u32) -> Result<()> {
    validate_existing_root(root)?;
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| Error::InvalidPolicy {
            field: "git.commit",
            reason: error.to_string(),
        })?;
    if output.status.success() {
        return Ok(());
    }
    Err(Error::InvalidPolicy {
        field: "git.commit",
        reason: bounded_output_text(output.stderr, max_stderr_bytes)?
            .trim()
            .to_owned(),
    })
}

fn change_request_body_with_evidence(
    draft: &ChangeRequestDraft,
    summary: Option<&WorkspaceMutationSummary>,
) -> String {
    let Some(value) = summary else {
        return draft.body.clone();
    };
    format!(
        "{}\n\nVerified workspace summary:\n- changed files: {}\n```\n{}\n```",
        draft.body, value.changed_file_count, value.diff_stat
    )
}

fn run_effect_commands(
    plan: &CommandExecutionPlan,
    limits: CommandRunnerLimits,
    results: &mut Vec<PhasedCommandExecutionResult>,
) -> Result<CommandExecutionRunStatus> {
    for effect_plan in &plan.effects {
        let status = run_command_slice(
            &effect_plan.commands,
            CommandExecutionPhase::Effect,
            Some(effect_plan.effect_index),
            limits,
            results,
        )?;
        if status != CommandExecutionRunStatus::Succeeded {
            return Ok(status);
        }
    }
    Ok(CommandExecutionRunStatus::Succeeded)
}

fn summarize_execution_workspace(
    plan: &CommandExecutionPlan,
    limits: CommandRunnerLimits,
) -> Result<Option<WorkspaceMutationSummary>> {
    let Some(isolation) = &plan.isolation else {
        return Ok(None);
    };
    let root = Path::new(&isolation.worktree_root);
    if !root.exists() {
        return Ok(None);
    }
    let changed_files = git_output_lines(root, &["diff", "--name-only"], limits.max_stdout_bytes)?;
    let diff_stat = git_output_text(root, &["diff", "--stat"], limits.max_stdout_bytes)?;
    let changed_file_count = bounded_u32("changed_file_count", changed_files.len())?;
    let diff_stat_bytes = bounded_u32("diff_stat_bytes", diff_stat.len())?;
    Ok(Some(WorkspaceMutationSummary {
        root: isolation.worktree_root.clone(),
        changed_file_count,
        changed_files,
        diff_stat,
        diff_stat_bytes,
    }))
}

fn git_output_lines(root: &Path, args: &[&str], max_bytes: u32) -> Result<Vec<String>> {
    let text = git_output_text(root, args, max_bytes)?;
    Ok(text
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect())
}

fn git_output_text(root: &Path, args: &[&str], max_bytes: u32) -> Result<String> {
    validate_existing_root(root)?;
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| Error::InvalidPolicy {
            field: "git.summary",
            reason: error.to_string(),
        })?;
    if !output.status.success() {
        return Err(Error::InvalidPolicy {
            field: "git.summary",
            reason: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }
    bounded_output_text(output.stdout, max_bytes)
}

fn run_command_slice(
    commands: &[ExecutableCommand],
    phase: CommandExecutionPhase,
    effect_index: Option<u32>,
    limits: CommandRunnerLimits,
    results: &mut Vec<PhasedCommandExecutionResult>,
) -> Result<CommandExecutionRunStatus> {
    validate_count("runner.command_count", commands.len(), limits.max_commands)?;
    for command in commands {
        let result = execute_one_command(command, limits)?;
        let status = result.status;
        results.push(PhasedCommandExecutionResult {
            phase,
            effect_index,
            result,
        });
        if status != CommandExecutionStatus::Succeeded {
            return Ok(CommandExecutionRunStatus::Failed);
        }
    }
    Ok(CommandExecutionRunStatus::Succeeded)
}

fn execute_one_command(
    command: &ExecutableCommand,
    limits: CommandRunnerLimits,
) -> Result<CommandExecutionResult> {
    validate_non_empty("command.program", &command.program)?;
    validate_existing_root(Path::new(&command.working_directory))?;
    let mut child = Command::new(&command.program)
        .args(&command.args)
        .current_dir(&command.working_directory)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| Error::InvalidPolicy {
            field: "command.spawn",
            reason: error.to_string(),
        })?;
    let output_cap_exceeded = Arc::new(AtomicBool::new(false));
    let stdout_reader = spawn_bounded_reader(
        "stdout",
        child.stdout.take(),
        limits.max_stdout_bytes,
        Arc::clone(&output_cap_exceeded),
    )?;
    let stderr_reader = spawn_bounded_reader(
        "stderr",
        child.stderr.take(),
        limits.max_stderr_bytes,
        Arc::clone(&output_cap_exceeded),
    )?;
    let wait = wait_for_child(&mut child, limits.timeout_ms, &output_cap_exceeded)?;
    let captured = collect_command_output(stdout_reader, stderr_reader)?;
    let (status, exit_code) = match wait {
        ChildWaitStatus::Exited(status) if output_cap_exceeded.load(Ordering::SeqCst) => {
            (CommandExecutionStatus::OutputExceeded, status.code())
        }
        ChildWaitStatus::Exited(status) if status.success() => {
            (CommandExecutionStatus::Succeeded, status.code())
        }
        ChildWaitStatus::Exited(status) => (CommandExecutionStatus::Failed, status.code()),
        ChildWaitStatus::TimedOut => (CommandExecutionStatus::TimedOut, None),
        ChildWaitStatus::OutputExceeded(status) => (
            CommandExecutionStatus::OutputExceeded,
            status.and_then(|value| value.code()),
        ),
    };
    command_result(
        command,
        status,
        exit_code,
        captured.stdout,
        captured.stderr,
        limits,
    )
}

struct CapturedCommandOutput {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

enum ChildWaitStatus {
    Exited(ExitStatus),
    TimedOut,
    OutputExceeded(Option<ExitStatus>),
}

fn spawn_bounded_reader(
    stream_name: &'static str,
    stream: Option<impl Read + Send + 'static>,
    max_bytes: u32,
    output_cap_exceeded: Arc<AtomicBool>,
) -> Result<thread::JoinHandle<Result<Vec<u8>>>> {
    let Some(mut stream) = stream else {
        return Err(Error::InvalidPolicy {
            field: stream_name,
            reason: "command stream was not piped".to_owned(),
        });
    };
    let max_len = usize::try_from(max_bytes).map_err(|_error| Error::BoundExceeded {
        field: stream_name,
        actual: u32::MAX,
        max: max_bytes,
    })?;
    Ok(thread::spawn(move || {
        let mut output = Vec::with_capacity(max_len.min(4096));
        let mut buffer = [0_u8; 1024];
        loop {
            let bytes_read = stream
                .read(&mut buffer)
                .map_err(|error| Error::InvalidPolicy {
                    field: stream_name,
                    reason: error.to_string(),
                })?;
            if bytes_read == 0 {
                return Ok(output);
            }
            let remaining = max_len.saturating_sub(output.len());
            let to_keep = remaining.min(bytes_read);
            if to_keep > 0 {
                let Some(bytes) = buffer.get(..to_keep) else {
                    return Err(Error::InvalidPolicy {
                        field: stream_name,
                        reason: "reader buffer slice was out of bounds".to_owned(),
                    });
                };
                output.extend_from_slice(bytes);
            }
            if bytes_read > remaining {
                output_cap_exceeded.store(true, Ordering::SeqCst);
                output.push(0);
                return Ok(output);
            }
        }
    }))
}

fn wait_for_child(
    child: &mut Child,
    timeout_ms: u64,
    output_cap_exceeded: &AtomicBool,
) -> Result<ChildWaitStatus> {
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(ChildWaitStatus::Exited(status)),
            Ok(None) if output_cap_exceeded.load(Ordering::SeqCst) => {
                let _kill_result = child.kill();
                let status = child.wait().map_err(|error| Error::InvalidPolicy {
                    field: "command.wait",
                    reason: error.to_string(),
                })?;
                return Ok(ChildWaitStatus::OutputExceeded(Some(status)));
            }
            Ok(None) if Instant::now() >= deadline => {
                let _kill_result = child.kill();
                child.wait().map_err(|error| Error::InvalidPolicy {
                    field: "command.wait",
                    reason: error.to_string(),
                })?;
                return Ok(ChildWaitStatus::TimedOut);
            }
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(error) => {
                return Err(Error::InvalidPolicy {
                    field: "command.wait",
                    reason: error.to_string(),
                });
            }
        }
    }
}

fn collect_command_output(
    stdout_reader: thread::JoinHandle<Result<Vec<u8>>>,
    stderr_reader: thread::JoinHandle<Result<Vec<u8>>>,
) -> Result<CapturedCommandOutput> {
    Ok(CapturedCommandOutput {
        stdout: join_reader("stdout", stdout_reader)?,
        stderr: join_reader("stderr", stderr_reader)?,
    })
}

fn join_reader(
    stream_name: &'static str,
    reader: thread::JoinHandle<Result<Vec<u8>>>,
) -> Result<Vec<u8>> {
    reader.join().map_err(|_error| Error::InvalidPolicy {
        field: stream_name,
        reason: "command output reader panicked".to_owned(),
    })?
}

fn command_result(
    command: &ExecutableCommand,
    status: CommandExecutionStatus,
    exit_code: Option<i32>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    limits: CommandRunnerLimits,
) -> Result<CommandExecutionResult> {
    let stdout_bytes = bounded_u32("stdout_bytes", stdout.len())?;
    let stderr_bytes = bounded_u32("stderr_bytes", stderr.len())?;
    let output_status =
        if stdout_bytes > limits.max_stdout_bytes || stderr_bytes > limits.max_stderr_bytes {
            CommandExecutionStatus::OutputExceeded
        } else {
            status
        };
    Ok(CommandExecutionResult {
        command: command.clone(),
        status: output_status,
        exit_code,
        stdout_bytes,
        stderr_bytes,
        stdout: bounded_output_text(stdout, limits.max_stdout_bytes)?,
        stderr: bounded_output_text(stderr, limits.max_stderr_bytes)?,
    })
}

fn bounded_output_text(output: Vec<u8>, max_bytes: u32) -> Result<String> {
    let max_len = usize::try_from(max_bytes).map_err(|_error| Error::BoundExceeded {
        field: "output_bytes",
        actual: u32::MAX,
        max: max_bytes,
    })?;
    let slice = if output.len() > max_len {
        let Some(value) = output.get(..max_len) else {
            return Err(Error::InvalidPolicy {
                field: "output_bytes",
                reason: "output bound did not align with captured output".to_owned(),
            });
        };
        value
    } else {
        output.as_slice()
    };
    Ok(String::from_utf8_lossy(slice).into_owned())
}

pub fn build_command_execution_plan(
    root: &Path,
    effects: &[Effect],
    limits: ExecutablePlanLimits,
) -> Result<CommandExecutionPlan> {
    let effect_plans = plan_executable_effects(root, effects, limits)?;
    let preflight = preflight_executable_effects(root, &effect_plans, limits)?;
    Ok(CommandExecutionPlan {
        preflight,
        setup_commands: Vec::new(),
        effects: effect_plans,
        cleanup_commands: Vec::new(),
        isolation: None,
        git_push: None,
    })
}

pub fn build_isolated_git_worktree_execution_plan(
    root: &Path,
    effects: &[Effect],
    limits: ExecutablePlanLimits,
    isolation: GitWorktreeIsolationRequest,
) -> Result<CommandExecutionPlan> {
    limits.validate()?;
    validate_existing_root(root)?;
    validate_isolation_request(root, &isolation)?;
    let worktree_root = isolation.worktree_root.clone();
    let source_effect_plans = plan_executable_effects_for_workspace(root, effects, limits, true)?;
    let effect_plans = remap_effect_plan_paths(&source_effect_plans, root, &worktree_root);
    let setup_commands = git_worktree_setup_commands(root, &isolation)?;
    let cleanup_commands = git_worktree_cleanup_commands(root, &isolation);
    let preflight = preflight_isolated_git_worktree(root, &effect_plans, &isolation, limits)?;
    Ok(CommandExecutionPlan {
        preflight,
        setup_commands,
        effects: effect_plans,
        cleanup_commands,
        isolation: Some(GitWorktreeIsolationPlan {
            source_root: root.to_string_lossy().into_owned(),
            worktree_root: worktree_root.to_string_lossy().into_owned(),
            base_ref: isolation.base_ref,
            cleanup_on_completion: isolation.cleanup_on_completion,
        }),
        git_push: None,
    })
}

fn remap_effect_plan_paths(
    effect_plans: &[ExecutableEffectPlan],
    source_root: &Path,
    worktree_root: &Path,
) -> Vec<ExecutableEffectPlan> {
    let mut remapped = Vec::with_capacity(effect_plans.len());
    for effect_plan in effect_plans {
        let mut effect_plan = effect_plan.clone();
        for command in &mut effect_plan.commands {
            command.working_directory =
                remap_path_text(&command.working_directory, source_root, worktree_root);
            for arg in &mut command.args {
                *arg = remap_path_text(arg, source_root, worktree_root);
            }
            command.description = command.description.replace(
                &source_root.to_string_lossy().into_owned(),
                worktree_root.to_string_lossy().as_ref(),
            );
        }
        remapped.push(effect_plan);
    }
    remapped
}

fn remap_path_text(value: &str, source_root: &Path, worktree_root: &Path) -> String {
    let path = Path::new(value);
    if !path.is_absolute() {
        return value.to_owned();
    }
    let Ok(relative) = path.strip_prefix(source_root) else {
        return value.to_owned();
    };
    if relative.as_os_str().is_empty() {
        return worktree_root.to_string_lossy().into_owned();
    }
    worktree_root.join(relative).to_string_lossy().into_owned()
}

pub fn build_isolated_git_worktree_execution_plan_with_push(
    root: &Path,
    effects: &[Effect],
    limits: ExecutablePlanLimits,
    isolation: GitWorktreeIsolationRequest,
    git_push: GitPushRequest,
) -> Result<CommandExecutionPlan> {
    validate_git_remote(&git_push.remote)?;
    let mut plan = build_isolated_git_worktree_execution_plan(root, effects, limits, isolation)?;
    plan.git_push = Some(GitPushPlan {
        remote: git_push.remote,
    });
    Ok(plan)
}

pub fn preflight_isolated_git_worktree(
    root: &Path,
    effect_plans: &[ExecutableEffectPlan],
    isolation: &GitWorktreeIsolationRequest,
    limits: ExecutablePlanLimits,
) -> Result<WorkspacePreflightReport> {
    limits.validate()?;
    validate_existing_root(root)?;
    validate_isolation_request(root, isolation)?;
    validate_count("effect_count", effect_plans.len(), limits.max_effects)?;

    let mut command_count = 0u32;
    let mut mutating_command_count = 0u32;
    let mut has_cargo_command = false;
    let mut has_nix_command = false;
    let mut has_deferred_effect = false;
    for effect_plan in effect_plans {
        if effect_plan.deferred_reason.is_some() {
            has_deferred_effect = true;
        }
        validate_count(
            "command_count",
            effect_plan.commands.len(),
            limits.max_commands,
        )?;
        for command in &effect_plan.commands {
            command_count = checked_increment("command_count", command_count, limits.max_commands)?;
            if command.mutates_workspace {
                mutating_command_count = checked_increment(
                    "mutating_command_count",
                    mutating_command_count,
                    limits.max_commands,
                )?;
            }
            if command.program == "cargo" {
                has_cargo_command = true;
            }
            if command.program == "nix" {
                has_nix_command = true;
            }
        }
    }
    for _command in git_worktree_setup_commands(root, isolation)? {
        command_count = checked_increment("command_count", command_count, limits.max_commands)?;
        mutating_command_count = checked_increment(
            "mutating_command_count",
            mutating_command_count,
            limits.max_commands,
        )?;
    }
    for command in git_worktree_cleanup_commands(root, isolation) {
        command_count = checked_increment("command_count", command_count, limits.max_commands)?;
        if command.mutates_workspace {
            mutating_command_count = checked_increment(
                "mutating_command_count",
                mutating_command_count,
                limits.max_commands,
            )?;
        }
    }

    let mut checks = Vec::with_capacity(8);
    push_command_available_check(&mut checks, "git_available", "git");
    if has_cargo_command {
        push_command_available_check(&mut checks, "cargo_available", "cargo");
    }
    if has_nix_command {
        push_command_available_check(&mut checks, "nix_available", "nix");
    }
    push_git_repository_check(&mut checks, root);
    push_ref_resolves_check(&mut checks, root, &isolation.base_ref);
    push_worktree_parent_check(&mut checks, &isolation.worktree_root);
    push_worktree_absent_check(&mut checks, &isolation.worktree_root);
    push_deferred_effect_check(&mut checks, has_deferred_effect);

    let status = if checks
        .iter()
        .all(|check| check.status == PreflightCheckStatus::Pass)
    {
        PreflightStatus::Ready
    } else {
        PreflightStatus::Blocked
    };
    Ok(WorkspacePreflightReport {
        status,
        root: root.to_string_lossy().into_owned(),
        command_count,
        mutating_command_count,
        checks,
    })
}

pub fn preflight_executable_effects(
    root: &Path,
    effect_plans: &[ExecutableEffectPlan],
    limits: ExecutablePlanLimits,
) -> Result<WorkspacePreflightReport> {
    limits.validate()?;
    validate_existing_root(root)?;
    validate_count("effect_count", effect_plans.len(), limits.max_effects)?;

    let mut command_count = 0u32;
    let mut mutating_command_count = 0u32;
    let mut has_cargo_command = false;
    let mut has_nix_command = false;
    let mut has_deferred_effect = false;
    for effect_plan in effect_plans {
        if effect_plan.deferred_reason.is_some() {
            has_deferred_effect = true;
        }
        validate_count(
            "command_count",
            effect_plan.commands.len(),
            limits.max_commands,
        )?;
        for command in &effect_plan.commands {
            command_count = checked_increment("command_count", command_count, limits.max_commands)?;
            if command.mutates_workspace {
                mutating_command_count = checked_increment(
                    "mutating_command_count",
                    mutating_command_count,
                    limits.max_commands,
                )?;
            }
            if command.program == "cargo" {
                has_cargo_command = true;
            }
            if command.program == "nix" {
                has_nix_command = true;
            }
        }
    }

    let mut checks = Vec::with_capacity(6);
    push_command_available_check(&mut checks, "git_available", "git");
    if has_cargo_command {
        push_command_available_check(&mut checks, "cargo_available", "cargo");
    }
    if has_nix_command {
        push_command_available_check(&mut checks, "nix_available", "nix");
    }
    push_git_repository_check(&mut checks, root);
    if mutating_command_count > 0 {
        push_clean_worktree_check(&mut checks, root);
    }
    push_deferred_effect_check(&mut checks, has_deferred_effect);

    let status = if checks
        .iter()
        .all(|check| check.status == PreflightCheckStatus::Pass)
    {
        PreflightStatus::Ready
    } else {
        PreflightStatus::Blocked
    };
    Ok(WorkspacePreflightReport {
        status,
        root: root.to_string_lossy().into_owned(),
        command_count,
        mutating_command_count,
        checks,
    })
}

pub fn plan_executable_effects(
    root: &Path,
    effects: &[Effect],
    limits: ExecutablePlanLimits,
) -> Result<Vec<ExecutableEffectPlan>> {
    plan_executable_effects_for_workspace(root, effects, limits, true)
}

fn plan_executable_effects_for_workspace(
    root: &Path,
    effects: &[Effect],
    limits: ExecutablePlanLimits,
    require_existing_root: bool,
) -> Result<Vec<ExecutableEffectPlan>> {
    limits.validate()?;
    if require_existing_root {
        validate_existing_root(root)?;
    }
    validate_count("effect_count", effects.len(), limits.max_effects)?;

    let mut plans = Vec::with_capacity(effects.len());
    for (index, effect) in effects.iter().enumerate() {
        plans.push(plan_executable_effect(root, index, effect, limits)?);
    }
    Ok(plans)
}

fn plan_executable_effect(
    root: &Path,
    index: usize,
    effect: &Effect,
    limits: ExecutablePlanLimits,
) -> Result<ExecutableEffectPlan> {
    let effect_index = bounded_u32("effect_index", index)?;
    match effect {
        Effect::WriteUpdateBranch {
            branch_name,
            updates,
        } => plan_update_branch(root, effect_index, branch_name, updates, limits),
        Effect::RunChecks {
            branch_name,
            checks,
        } => {
            validate_non_empty("branch_name", branch_name)?;
            validate_count("check_count", checks.len(), limits.max_checks_per_effect)?;
            let mut commands = Vec::with_capacity(checks.len());
            for check in checks {
                commands.push(check_command(
                    root,
                    &check.command,
                    format!("run checks on `{branch_name}`"),
                )?);
            }
            Ok(ExecutableEffectPlan {
                effect_index,
                effect_kind: "RunChecks".to_owned(),
                commands,
                deferred_reason: None,
                change_request_draft: None,
            })
        }
        Effect::ProducePatchSeries {
            branch_name,
            updates,
        } => {
            validate_non_empty("branch_name", branch_name)?;
            validate_count("update_count", updates.len(), limits.max_updates_per_effect)?;
            let patch_path = patch_path_for_branch(root, branch_name)?;
            let command = ExecutableCommand {
                program: "git".to_owned(),
                args: vec![
                    "diff".to_owned(),
                    "--binary".to_owned(),
                    "--output".to_owned(),
                    patch_path.to_string_lossy().into_owned(),
                ],
                working_directory: root.to_string_lossy().into_owned(),
                description: format!("write patch series for `{branch_name}`"),
                mutates_workspace: false,
            };
            Ok(ExecutableEffectPlan {
                effect_index,
                effect_kind: "ProducePatchSeries".to_owned(),
                commands: vec![command],
                deferred_reason: None,
                change_request_draft: None,
            })
        }
        Effect::OpenChangeRequest { draft } => plan_change_request_draft(effect_index, draft),
        Effect::AskHermes { .. } => deferred(effect_index, "AskHermes", "requires a Hermes client"),
        Effect::EscalateForHumanReview { .. } => deferred(
            effect_index,
            "EscalateForHumanReview",
            "requires an escalation sink",
        ),
        Effect::PostReviewComment { .. } => deferred(
            effect_index,
            "PostReviewComment",
            "requires a concrete forge client",
        ),
        Effect::SubmitReview { .. } => deferred(
            effect_index,
            "SubmitReview",
            "requires a concrete forge client",
        ),
        Effect::ProduceReviewPatch { .. } => deferred(
            effect_index,
            "ProduceReviewPatch",
            "requires a concrete forge client",
        ),
        Effect::EscalateReview { .. } => deferred(
            effect_index,
            "EscalateReview",
            "requires an escalation sink",
        ),
    }
}

fn plan_change_request_draft(
    effect_index: u32,
    draft: &ChangeRequestDraft,
) -> Result<ExecutableEffectPlan> {
    validate_non_empty("change_request.title", &draft.title)?;
    validate_non_empty("change_request.body", &draft.body)?;
    validate_non_empty("change_request.branch_name", &draft.branch_name)?;
    Ok(ExecutableEffectPlan {
        effect_index,
        effect_kind: "PrepareChangeRequestDraft".to_owned(),
        commands: Vec::new(),
        deferred_reason: None,
        change_request_draft: Some(draft.clone()),
    })
}

fn plan_update_branch(
    root: &Path,
    effect_index: u32,
    branch_name: &str,
    updates: &[UpdateCandidate],
    limits: ExecutablePlanLimits,
) -> Result<ExecutableEffectPlan> {
    validate_non_empty("branch_name", branch_name)?;
    validate_count("update_count", updates.len(), limits.max_updates_per_effect)?;

    let mut commands = Vec::with_capacity(updates.len().saturating_add(2));
    commands.push(ExecutableCommand {
        program: "git".to_owned(),
        args: vec!["switch".to_owned(), "-C".to_owned(), branch_name.to_owned()],
        working_directory: root.to_string_lossy().into_owned(),
        description: format!("create or reset update branch `{branch_name}`"),
        mutates_workspace: true,
    });
    for update in updates {
        commands.extend(package_update_commands(root, update)?);
    }
    commands.push(ExecutableCommand {
        program: "git".to_owned(),
        args: vec!["diff".to_owned(), "--name-only".to_owned()],
        working_directory: root.to_string_lossy().into_owned(),
        description: "list files changed by package updates".to_owned(),
        mutates_workspace: false,
    });

    Ok(ExecutableEffectPlan {
        effect_index,
        effect_kind: "WriteUpdateBranch".to_owned(),
        commands,
        deferred_reason: None,
        change_request_draft: None,
    })
}

fn package_update_commands(
    root: &Path,
    update: &UpdateCandidate,
) -> Result<Vec<ExecutableCommand>> {
    match update.ecosystem {
        Ecosystem::Cargo => cargo_update_commands(root, update),
        Ecosystem::Nix => Ok(vec![nix_flake_update_command(root, update)?]),
        _ => Err(Error::InvalidPolicy {
            field: "update.ecosystem",
            reason: "only Cargo and Nix update commands are executable in this shell slice"
                .to_owned(),
        }),
    }
}

fn cargo_update_commands(root: &Path, update: &UpdateCandidate) -> Result<Vec<ExecutableCommand>> {
    validate_non_empty("dependency.name", &update.dependency.value)?;
    validate_non_empty("target_version", &update.target_version.value)?;
    let manifest_path = safe_relative_path(root, &update.manifest_path)?;
    let mut commands = Vec::new();
    if update.update_kind == UpdateKind::Major && manifest_path.exists() {
        commands.extend(cargo_manifest_edit_commands(root, &manifest_path, update)?);
    }
    commands.push(cargo_lock_update_command(root, &manifest_path, update));
    Ok(commands)
}

fn cargo_lock_update_command(
    root: &Path,
    manifest_path: &Path,
    update: &UpdateCandidate,
) -> ExecutableCommand {
    ExecutableCommand {
        program: "cargo".to_owned(),
        args: vec![
            "update".to_owned(),
            "--manifest-path".to_owned(),
            manifest_path.to_string_lossy().into_owned(),
            "--package".to_owned(),
            update.dependency.value.clone(),
            "--precise".to_owned(),
            update.target_version.value.clone(),
        ],
        working_directory: root.to_string_lossy().into_owned(),
        description: format!(
            "update Cargo dependency `{}` to `{}`",
            update.dependency.value, update.target_version.value
        ),
        mutates_workspace: true,
    }
}

fn cargo_manifest_edit_commands(
    root: &Path,
    manifest_path: &Path,
    update: &UpdateCandidate,
) -> Result<Vec<ExecutableCommand>> {
    let manifest_paths =
        cargo_dependency_manifest_paths(root, manifest_path, &update.dependency.value)?;
    let mut commands = Vec::with_capacity(manifest_paths.len());
    for path in manifest_paths {
        commands.push(cargo_add_command(root, &path, update)?);
    }
    Ok(commands)
}

fn cargo_dependency_manifest_paths(
    root: &Path,
    manifest_path: &Path,
    dependency: &str,
) -> Result<Vec<PathBuf>> {
    let discovery = CargoManifestDiscovery::new(
        root.to_path_buf(),
        CargoDiscoveryLimits {
            max_depth: 12,
            max_manifests: MAX_CARGO_MAJOR_MANIFEST_COMMANDS,
        },
    )?;
    let manifest_path_text = manifest_path
        .strip_prefix(root)
        .unwrap_or(manifest_path)
        .to_string_lossy()
        .into_owned();
    let mut manifests = Vec::new();
    for observation in discovery.discover()? {
        let has_dependency = observation
            .dependencies
            .iter()
            .any(|declared| declared.name.value == dependency);
        if !has_dependency {
            continue;
        }
        manifests.push(root.join(observation.manifest_path));
    }
    if manifests.is_empty() && manifest_path.exists() {
        return Err(Error::InvalidPolicy {
            field: "update.dependency",
            reason: format!(
                "Cargo major update dependency `{dependency}` was not found in discovered manifests for `{manifest_path_text}`"
            ),
        });
    }
    Ok(manifests)
}

fn cargo_add_command(
    root: &Path,
    manifest_path: &Path,
    update: &UpdateCandidate,
) -> Result<ExecutableCommand> {
    let mut args = vec![
        "add".to_owned(),
        "--manifest-path".to_owned(),
        manifest_path.to_string_lossy().into_owned(),
        format!(
            "{}@{}",
            update.dependency.value, update.target_version.value
        ),
    ];
    if manifest_dependency_disables_default_features(manifest_path, &update.dependency.value)? {
        args.push("--no-default-features".to_owned());
    }
    Ok(ExecutableCommand {
        program: "cargo".to_owned(),
        args,
        working_directory: root.to_string_lossy().into_owned(),
        description: format!(
            "edit Cargo manifest `{}` requirement for `{}` to `{}`",
            manifest_path.display(),
            update.dependency.value,
            update.target_version.value
        ),
        mutates_workspace: true,
    })
}

fn manifest_dependency_disables_default_features(
    manifest_path: &Path,
    dependency: &str,
) -> Result<bool> {
    let contents = fs::read_to_string(manifest_path).map_err(|error| Error::InvalidPolicy {
        field: "manifest_path",
        reason: format!(
            "failed to read Cargo manifest `{}`: {error}",
            manifest_path.display()
        ),
    })?;
    let document = contents
        .parse::<DocumentMut>()
        .map_err(|error| Error::InvalidPolicy {
            field: "manifest_path",
            reason: format!(
                "failed to parse Cargo manifest `{}`: {error}",
                manifest_path.display()
            ),
        })?;
    let direct_dependency_disables_defaults =
        ["dependencies", "dev-dependencies", "build-dependencies"]
            .iter()
            .any(|section| {
                dependency_item_disables_default_features(document.get(section), dependency)
            });
    let workspace_dependency_disables_defaults = document
        .get("workspace")
        .and_then(Item::as_table_like)
        .and_then(|workspace| workspace.get("dependencies"))
        .is_some_and(|table| dependency_item_disables_default_features(Some(table), dependency));
    Ok(direct_dependency_disables_defaults || workspace_dependency_disables_defaults)
}

fn dependency_item_disables_default_features(table: Option<&Item>, dependency: &str) -> bool {
    let Some(item) = table
        .and_then(Item::as_table_like)
        .and_then(|table| table.get(dependency))
    else {
        return false;
    };
    item.as_table_like()
        .and_then(|dependency_table| dependency_table.get("default-features"))
        .and_then(Item::as_bool)
        == Some(false)
}

fn nix_flake_update_command(root: &Path, update: &UpdateCandidate) -> Result<ExecutableCommand> {
    validate_non_empty("dependency.name", &update.dependency.value)?;
    let manifest_path = safe_relative_path(root, &update.manifest_path)?;
    if manifest_path.file_name().and_then(|name| name.to_str()) != Some("flake.nix") {
        return Err(Error::InvalidPolicy {
            field: "update.manifest_path",
            reason: "Nix update commands require a flake.nix manifest path".to_owned(),
        });
    }
    let flake_directory = manifest_path.parent().ok_or_else(|| Error::InvalidPolicy {
        field: "update.manifest_path",
        reason: "Nix flake manifest path must have a parent directory".to_owned(),
    })?;
    Ok(ExecutableCommand {
        program: "nix".to_owned(),
        args: vec![
            "flake".to_owned(),
            "update".to_owned(),
            update.dependency.value.clone(),
            "--flake".to_owned(),
            flake_directory.to_string_lossy().into_owned(),
        ],
        working_directory: root.to_string_lossy().into_owned(),
        description: format!("update Nix flake input `{}`", update.dependency.value),
        mutates_workspace: true,
    })
}

fn git_worktree_setup_commands(
    root: &Path,
    isolation: &GitWorktreeIsolationRequest,
) -> Result<Vec<ExecutableCommand>> {
    validate_isolation_request(root, isolation)?;
    Ok(vec![ExecutableCommand {
        program: "git".to_owned(),
        args: vec![
            "worktree".to_owned(),
            "add".to_owned(),
            "--detach".to_owned(),
            isolation.worktree_root.to_string_lossy().into_owned(),
            isolation.base_ref.clone(),
        ],
        working_directory: root.to_string_lossy().into_owned(),
        description: format!(
            "create isolated Git worktree at `{}`",
            isolation.worktree_root.display()
        ),
        mutates_workspace: true,
    }])
}

fn git_worktree_cleanup_commands(
    root: &Path,
    isolation: &GitWorktreeIsolationRequest,
) -> Vec<ExecutableCommand> {
    if !isolation.cleanup_on_completion {
        return Vec::new();
    }
    vec![ExecutableCommand {
        program: "git".to_owned(),
        args: vec![
            "worktree".to_owned(),
            "remove".to_owned(),
            "--force".to_owned(),
            isolation.worktree_root.to_string_lossy().into_owned(),
        ],
        working_directory: root.to_string_lossy().into_owned(),
        description: format!(
            "remove isolated Git worktree `{}` after execution",
            isolation.worktree_root.display()
        ),
        mutates_workspace: true,
    }]
}

fn push_command_available_check(
    checks: &mut Vec<WorkspacePreflightCheck>,
    name: &str,
    program: &str,
) {
    let status = Command::new(program).arg("--version").output();
    match status {
        Ok(output) if output.status.success() => checks.push(WorkspacePreflightCheck {
            name: name.to_owned(),
            status: PreflightCheckStatus::Pass,
            detail: format!("`{program}` is available"),
        }),
        Ok(output) => checks.push(WorkspacePreflightCheck {
            name: name.to_owned(),
            status: PreflightCheckStatus::Fail,
            detail: format!("`{program}` exited with status {:?}", output.status.code()),
        }),
        Err(error) => checks.push(WorkspacePreflightCheck {
            name: name.to_owned(),
            status: PreflightCheckStatus::Fail,
            detail: format!("`{program}` is unavailable: {error}"),
        }),
    }
}

fn push_git_repository_check(checks: &mut Vec<WorkspacePreflightCheck>, root: &Path) {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("rev-parse")
        .arg("--show-toplevel")
        .output();
    match output {
        Ok(value) if value.status.success() => checks.push(WorkspacePreflightCheck {
            name: "git_repository".to_owned(),
            status: PreflightCheckStatus::Pass,
            detail: String::from_utf8_lossy(&value.stdout).trim().to_owned(),
        }),
        Ok(value) => checks.push(WorkspacePreflightCheck {
            name: "git_repository".to_owned(),
            status: PreflightCheckStatus::Fail,
            detail: String::from_utf8_lossy(&value.stderr).trim().to_owned(),
        }),
        Err(error) => checks.push(WorkspacePreflightCheck {
            name: "git_repository".to_owned(),
            status: PreflightCheckStatus::Fail,
            detail: error.to_string(),
        }),
    }
}

fn push_clean_worktree_check(checks: &mut Vec<WorkspacePreflightCheck>, root: &Path) {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("status")
        .arg("--porcelain")
        .output();
    match output {
        Ok(value) if value.status.success() && value.stdout.is_empty() => {
            checks.push(WorkspacePreflightCheck {
                name: "clean_worktree".to_owned(),
                status: PreflightCheckStatus::Pass,
                detail: "workspace has no tracked or untracked changes".to_owned(),
            });
        }
        Ok(value) if value.status.success() => checks.push(WorkspacePreflightCheck {
            name: "clean_worktree".to_owned(),
            status: PreflightCheckStatus::Fail,
            detail: "workspace has tracked or untracked changes".to_owned(),
        }),
        Ok(value) => checks.push(WorkspacePreflightCheck {
            name: "clean_worktree".to_owned(),
            status: PreflightCheckStatus::Fail,
            detail: String::from_utf8_lossy(&value.stderr).trim().to_owned(),
        }),
        Err(error) => checks.push(WorkspacePreflightCheck {
            name: "clean_worktree".to_owned(),
            status: PreflightCheckStatus::Fail,
            detail: error.to_string(),
        }),
    }
}

fn push_deferred_effect_check(
    checks: &mut Vec<WorkspacePreflightCheck>,
    has_deferred_effect: bool,
) {
    if has_deferred_effect {
        checks.push(WorkspacePreflightCheck {
            name: "no_deferred_effects".to_owned(),
            status: PreflightCheckStatus::Fail,
            detail: "one or more effects require a concrete shell client".to_owned(),
        });
        return;
    }
    checks.push(WorkspacePreflightCheck {
        name: "no_deferred_effects".to_owned(),
        status: PreflightCheckStatus::Pass,
        detail: "all effects have executable shell command plans".to_owned(),
    });
}

fn checked_increment(field: &'static str, value: u32, max: u32) -> Result<u32> {
    let Some(next) = value.checked_add(1) else {
        return Err(Error::BoundExceeded {
            field,
            actual: u32::MAX,
            max,
        });
    };
    if next <= max {
        return Ok(next);
    }
    Err(Error::BoundExceeded {
        field,
        actual: next,
        max,
    })
}

fn deferred(effect_index: u32, effect_kind: &str, reason: &str) -> Result<ExecutableEffectPlan> {
    Ok(ExecutableEffectPlan {
        effect_index,
        effect_kind: effect_kind.to_owned(),
        commands: Vec::new(),
        deferred_reason: Some(reason.to_owned()),
        change_request_draft: None,
    })
}

fn check_command(root: &Path, command: &str, description: String) -> Result<ExecutableCommand> {
    let mut parts = split_check_command(command)?;
    let Some(program) = parts.first().cloned() else {
        return Err(Error::InvalidPolicy {
            field: "check.command",
            reason: "check command must include a program".to_owned(),
        });
    };
    parts.remove(0);
    Ok(ExecutableCommand {
        program,
        args: parts,
        working_directory: root.to_string_lossy().into_owned(),
        description,
        mutates_workspace: false,
    })
}

fn split_check_command(command: &str) -> Result<Vec<String>> {
    validate_non_empty("check.command", command)?;
    if command.chars().any(|character| {
        matches!(
            character,
            '|' | '&' | ';' | '<' | '>' | '$' | '`' | '\\' | '\n' | '\r'
        )
    }) {
        return Err(Error::InvalidPolicy {
            field: "check.command",
            reason: "check commands must be direct argv commands without shell metacharacters"
                .to_owned(),
        });
    }
    let parts: Vec<String> = command.split_whitespace().map(str::to_owned).collect();
    if parts.is_empty() {
        return Err(Error::InvalidPolicy {
            field: "check.command",
            reason: "check command must include a program".to_owned(),
        });
    }
    Ok(parts)
}

fn safe_relative_path(root: &Path, relative: &str) -> Result<PathBuf> {
    validate_non_empty("relative_path", relative)?;
    let candidate = Path::new(relative);
    if candidate.is_absolute() {
        return Err(Error::InvalidPolicy {
            field: "relative_path",
            reason: "path must be relative to repository root".to_owned(),
        });
    }
    if candidate
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err(Error::InvalidPolicy {
            field: "relative_path",
            reason: "path must not traverse outside repository root".to_owned(),
        });
    }
    Ok(root.join(candidate))
}

fn patch_path_for_branch(root: &Path, branch_name: &str) -> Result<PathBuf> {
    let mut safe_name = String::with_capacity(branch_name.len());
    for character in branch_name.chars() {
        if character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.') {
            safe_name.push(character);
            continue;
        }
        safe_name.push('-');
    }
    validate_non_empty("patch_branch_name", &safe_name)?;
    Ok(root.join(format!("changebot-{safe_name}.patch")))
}

fn push_ref_resolves_check(checks: &mut Vec<WorkspacePreflightCheck>, root: &Path, base_ref: &str) {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("rev-parse")
        .arg("--verify")
        .arg(base_ref)
        .output();
    match output {
        Ok(value) if value.status.success() => checks.push(WorkspacePreflightCheck {
            name: "base_ref_resolves".to_owned(),
            status: PreflightCheckStatus::Pass,
            detail: format!("base ref `{base_ref}` resolves"),
        }),
        Ok(value) => checks.push(WorkspacePreflightCheck {
            name: "base_ref_resolves".to_owned(),
            status: PreflightCheckStatus::Fail,
            detail: String::from_utf8_lossy(&value.stderr).trim().to_owned(),
        }),
        Err(error) => checks.push(WorkspacePreflightCheck {
            name: "base_ref_resolves".to_owned(),
            status: PreflightCheckStatus::Fail,
            detail: error.to_string(),
        }),
    }
}

fn push_worktree_parent_check(checks: &mut Vec<WorkspacePreflightCheck>, worktree_root: &Path) {
    let Some(parent) = worktree_root.parent() else {
        checks.push(WorkspacePreflightCheck {
            name: "worktree_parent".to_owned(),
            status: PreflightCheckStatus::Fail,
            detail: "worktree path must have a parent directory".to_owned(),
        });
        return;
    };
    if parent.is_dir() {
        checks.push(WorkspacePreflightCheck {
            name: "worktree_parent".to_owned(),
            status: PreflightCheckStatus::Pass,
            detail: parent.to_string_lossy().into_owned(),
        });
        return;
    }
    checks.push(WorkspacePreflightCheck {
        name: "worktree_parent".to_owned(),
        status: PreflightCheckStatus::Fail,
        detail: "worktree parent directory does not exist".to_owned(),
    });
}

fn push_worktree_absent_check(checks: &mut Vec<WorkspacePreflightCheck>, worktree_root: &Path) {
    if worktree_root.exists() {
        checks.push(WorkspacePreflightCheck {
            name: "worktree_absent".to_owned(),
            status: PreflightCheckStatus::Fail,
            detail: "worktree target already exists".to_owned(),
        });
        return;
    }
    checks.push(WorkspacePreflightCheck {
        name: "worktree_absent".to_owned(),
        status: PreflightCheckStatus::Pass,
        detail: "worktree target is available".to_owned(),
    });
}

fn validate_isolation_request(root: &Path, isolation: &GitWorktreeIsolationRequest) -> Result<()> {
    validate_non_empty("base_ref", &isolation.base_ref)?;
    if !isolation.worktree_root.is_absolute() {
        return Err(Error::InvalidPolicy {
            field: "worktree_root",
            reason: "isolated worktree path must be absolute".to_owned(),
        });
    }
    if isolation.worktree_root == root {
        return Err(Error::InvalidPolicy {
            field: "worktree_root",
            reason: "isolated worktree path must differ from source root".to_owned(),
        });
    }
    if isolation
        .worktree_root
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err(Error::InvalidPolicy {
            field: "worktree_root",
            reason: "isolated worktree path must not contain parent traversal".to_owned(),
        });
    }
    Ok(())
}

fn validate_existing_root(root: &Path) -> Result<()> {
    if root.is_dir() {
        return Ok(());
    }
    Err(Error::InvalidPolicy {
        field: "repository_root",
        reason: "repository root must be an existing directory".to_owned(),
    })
}

fn validate_positive(field: &'static str, value: u32) -> Result<()> {
    if value > 0 {
        return Ok(());
    }
    Err(Error::InvalidBound { field })
}

fn validate_non_empty(field: &'static str, value: &str) -> Result<()> {
    if !value.is_empty() {
        return Ok(());
    }
    Err(Error::InvalidPolicy {
        field,
        reason: "value must not be empty".to_owned(),
    })
}

fn validate_git_remote(remote: &str) -> Result<()> {
    validate_non_empty("git_push.remote", remote)?;
    if remote.len() > 256 {
        return Err(Error::BoundExceeded {
            field: "git_push.remote_bytes",
            actual: u32::try_from(remote.len()).unwrap_or(u32::MAX),
            max: 256,
        });
    }
    if remote.chars().any(char::is_whitespace) {
        return Err(Error::InvalidPolicy {
            field: "git_push.remote",
            reason: "remote must not contain whitespace".to_owned(),
        });
    }
    if remote.contains('@') || remote.contains("://") {
        return Err(Error::InvalidPolicy {
            field: "git_push.remote",
            reason: "remote must be a configured remote name, not a credential-bearing URL"
                .to_owned(),
        });
    }
    Ok(())
}

fn validate_count(field: &'static str, actual: usize, max: u32) -> Result<()> {
    let actual_u32 = bounded_u32(field, actual)?;
    if actual_u32 <= max {
        return Ok(());
    }
    Err(Error::BoundExceeded {
        field,
        actual: actual_u32,
        max,
    })
}

fn bounded_u32(field: &'static str, value: usize) -> Result<u32> {
    u32::try_from(value).map_err(|_error| Error::BoundExceeded {
        field,
        actual: u32::MAX,
        max: u32::MAX,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    use changebot_core::{
        CheckCommand, DependencyName, PublicationMode, RiskLevel, UpdateKind, VersionText,
    };

    use super::*;

    static NEXT_TEST_DIRECTORY_ID: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn plans_executable_cargo_update_branch_commands() -> std::result::Result<(), String> {
        let root = create_test_directory("plans_executable_cargo_update_branch_commands")?;
        let effects = vec![Effect::WriteUpdateBranch {
            branch_name: "changebot/serde-1.0.1".to_owned(),
            updates: vec![sample_cargo_update()],
        }];

        let plans = plan_executable_effects(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        )
        .map_err(|error| error.to_string())?;

        assert_eq!(plans.len(), 1);
        let Some(plan) = plans.first() else {
            return Err("missing executable plan".to_owned());
        };
        assert_eq!(plan.effect_kind, "WriteUpdateBranch");
        assert_eq!(plan.commands.len(), 3);
        let Some(update_command) = plan.commands.get(1) else {
            return Err("missing cargo update command".to_owned());
        };
        assert_eq!(update_command.program, "cargo");
        assert!(update_command.args.iter().any(|arg| arg == "--package"));
        assert!(update_command.args.iter().any(|arg| arg == "--precise"));
        assert!(update_command.mutates_workspace);

        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn plans_executable_nix_flake_update_branch_commands() -> std::result::Result<(), String> {
        let root = create_test_directory("plans_executable_nix_flake_update_branch_commands")?;
        let effects = vec![Effect::WriteUpdateBranch {
            branch_name: "changebot/nixpkgs".to_owned(),
            updates: vec![sample_nix_update()],
        }];

        let plans = plan_executable_effects(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        )
        .map_err(|error| error.to_string())?;

        let Some(plan) = plans.first() else {
            return Err("missing executable plan".to_owned());
        };
        assert_eq!(plan.commands.len(), 3);
        let Some(update_command) = plan.commands.get(1) else {
            return Err("missing nix update command".to_owned());
        };
        assert_eq!(update_command.program, "nix");
        assert_eq!(
            update_command.args,
            vec![
                "flake",
                "update",
                "nixpkgs",
                "--flake",
                &root.to_string_lossy()
            ]
        );
        assert!(update_command.mutates_workspace);

        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn rejects_unsupported_update_for_executable_branch() -> std::result::Result<(), String> {
        let root = create_test_directory("rejects_unsupported_update_for_executable_branch")?;
        let mut update = sample_cargo_update();
        update.ecosystem = Ecosystem::Npm;
        let effects = vec![Effect::WriteUpdateBranch {
            branch_name: "changebot/not-supported".to_owned(),
            updates: vec![update],
        }];

        let result = plan_executable_effects(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "update.ecosystem",
                ..
            })
        ));
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn plans_cargo_major_manifest_edit_commands_for_workspace_members()
    -> std::result::Result<(), String> {
        let root = create_test_directory("plans_cargo_major_manifest_edit_commands")?;
        fs::create_dir_all(root.join("crates/core")).map_err(|error| error.to_string())?;
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\nsnafu = \"0.8\"\n",
        )
        .map_err(|error| error.to_string())?;
        fs::write(
            root.join("crates/core/Cargo.toml"),
            "[package]\nname = \"core\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\nsnafu = { version = \"0.8\", default-features = false }\n",
        )
        .map_err(|error| error.to_string())?;
        let mut update = sample_cargo_update();
        update.dependency.value = "snafu".to_owned();
        update.update_kind = UpdateKind::Major;
        update.target_version.value = "0.9.0".to_owned();
        let effects = vec![Effect::WriteUpdateBranch {
            branch_name: "changebot/snafu-0.9".to_owned(),
            updates: vec![update],
        }];

        let plans = plan_executable_effects(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        )
        .map_err(|error| error.to_string())?;

        let Some(plan) = plans.first() else {
            return Err("missing executable plan".to_owned());
        };
        assert_eq!(plan.commands.len(), 5);
        let cargo_add_count = plan
            .commands
            .iter()
            .filter(|command| {
                command.program == "cargo" && command.args.iter().any(|arg| arg == "add")
            })
            .count();
        assert_eq!(cargo_add_count, 2);
        assert!(plan.commands.iter().any(|command| {
            command.program == "cargo"
                && command
                    .args
                    .iter()
                    .any(|arg| arg == "--no-default-features")
                && command
                    .args
                    .iter()
                    .any(|arg| arg.ends_with("crates/core/Cargo.toml"))
        }));
        assert!(plan.commands.iter().any(|command| {
            command.program == "cargo" && command.args.iter().any(|arg| arg == "update")
        }));
        initialize_git_repository_with_commit(&root)?;
        let worktree_root = root.with_extension("major-worktree");
        let _ = fs::remove_dir_all(&worktree_root);
        let isolated_plan = build_isolated_git_worktree_execution_plan(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
            GitWorktreeIsolationRequest {
                worktree_root: worktree_root.clone(),
                base_ref: "HEAD".to_owned(),
                cleanup_on_completion: true,
            },
        )
        .map_err(|error| error.to_string())?;
        let Some(isolated_effect) = isolated_plan.effects.first() else {
            return Err("missing isolated effect".to_owned());
        };
        assert!(isolated_effect.commands.iter().any(|command| {
            command.program == "cargo"
                && command.args.iter().any(|arg| arg == "add")
                && command
                    .args
                    .iter()
                    .any(|arg| arg.ends_with("major-worktree/Cargo.toml"))
        }));
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn rejects_cargo_major_when_dependency_is_not_declared() -> std::result::Result<(), String> {
        let root = create_test_directory("rejects_cargo_major_when_dependency_is_not_declared")?;
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\nserde = \"1\"\n",
        )
        .map_err(|error| error.to_string())?;
        let mut update = sample_cargo_update();
        update.dependency.value = "snafu".to_owned();
        update.update_kind = UpdateKind::Major;
        let effects = vec![Effect::WriteUpdateBranch {
            branch_name: "changebot/snafu-0.9".to_owned(),
            updates: vec![update],
        }];

        let result = plan_executable_effects(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        );

        assert!(matches!(
            &result,
            Err(Error::InvalidPolicy {
                field: "update.dependency",
                ..
            })
        ));
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn rejects_manifest_path_traversal() -> std::result::Result<(), String> {
        let root = create_test_directory("rejects_manifest_path_traversal")?;
        let mut update = sample_cargo_update();
        update.manifest_path = "../Cargo.toml".to_owned();
        let effects = vec![Effect::WriteUpdateBranch {
            branch_name: "changebot/path".to_owned(),
            updates: vec![update],
        }];

        let result = plan_executable_effects(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "relative_path",
                ..
            })
        ));
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn preflight_ready_for_clean_git_workspace() -> std::result::Result<(), String> {
        let root = create_test_directory("preflight_ready_for_clean_git_workspace")?;
        initialize_git_repository(&root)?;
        let effects = vec![Effect::WriteUpdateBranch {
            branch_name: "changebot/serde-1.0.1".to_owned(),
            updates: vec![sample_cargo_update()],
        }];

        let execution_plan = build_command_execution_plan(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        )
        .map_err(|error| error.to_string())?;

        assert_eq!(execution_plan.preflight.status, PreflightStatus::Ready);
        assert_eq!(execution_plan.preflight.mutating_command_count, 2);
        assert!(
            execution_plan
                .preflight
                .checks
                .iter()
                .any(|check| check.name == "clean_worktree")
        );
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn preflight_blocks_dirty_git_workspace() -> std::result::Result<(), String> {
        let root = create_test_directory("preflight_blocks_dirty_git_workspace")?;
        initialize_git_repository(&root)?;
        fs::write(root.join("dirty.txt"), "untracked\n").map_err(|error| error.to_string())?;
        let effects = vec![Effect::WriteUpdateBranch {
            branch_name: "changebot/serde-1.0.1".to_owned(),
            updates: vec![sample_cargo_update()],
        }];

        let execution_plan = build_command_execution_plan(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        )
        .map_err(|error| error.to_string())?;

        assert_eq!(execution_plan.preflight.status, PreflightStatus::Blocked);
        assert!(execution_plan.preflight.checks.iter().any(|check| {
            check.name == "clean_worktree" && check.status == PreflightCheckStatus::Fail
        }));
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn preflight_blocks_deferred_effects() -> std::result::Result<(), String> {
        let root = create_test_directory("preflight_blocks_deferred_effects")?;
        initialize_git_repository(&root)?;
        let effects = vec![Effect::AskHermes {
            request: changebot_core::HermesRequest {
                purpose: changebot_core::HermesPurpose::AssessUpdateRisk,
                prompt: "assess update risk".to_owned(),
                context: "serde 1.0.0 -> 1.0.1".to_owned(),
                response_schema: "risk".to_owned(),
                max_context_bytes: 1024,
                max_attempts: 1,
            },
        }];

        let execution_plan = build_command_execution_plan(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        )
        .map_err(|error| error.to_string())?;

        assert_eq!(execution_plan.preflight.status, PreflightStatus::Blocked);
        assert!(execution_plan.preflight.checks.iter().any(|check| {
            check.name == "no_deferred_effects" && check.status == PreflightCheckStatus::Fail
        }));
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn isolated_plan_uses_git_worktree_and_allows_dirty_source() -> std::result::Result<(), String>
    {
        let root =
            create_test_directory("isolated_plan_uses_git_worktree_and_allows_dirty_source")?;
        initialize_git_repository_with_commit(&root)?;
        fs::write(root.join("dirty.txt"), "untracked\n").map_err(|error| error.to_string())?;
        let worktree_root = root.with_extension("worktree");
        let _ = fs::remove_dir_all(&worktree_root);
        let effects = vec![Effect::WriteUpdateBranch {
            branch_name: "changebot/serde-1.0.1".to_owned(),
            updates: vec![sample_cargo_update()],
        }];

        let execution_plan = build_isolated_git_worktree_execution_plan(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
            GitWorktreeIsolationRequest {
                worktree_root: worktree_root.clone(),
                base_ref: "HEAD".to_owned(),
                cleanup_on_completion: true,
            },
        )
        .map_err(|error| error.to_string())?;

        assert_eq!(execution_plan.preflight.status, PreflightStatus::Ready);
        assert_eq!(execution_plan.setup_commands.len(), 1);
        assert_eq!(execution_plan.cleanup_commands.len(), 1);
        assert!(execution_plan.isolation.is_some());
        assert!(execution_plan.preflight.checks.iter().any(|check| {
            check.name == "worktree_absent" && check.status == PreflightCheckStatus::Pass
        }));
        assert!(
            !execution_plan
                .preflight
                .checks
                .iter()
                .any(|check| check.name == "clean_worktree")
        );
        let Some(effect_plan) = execution_plan.effects.first() else {
            return Err("missing effect plan".to_owned());
        };
        assert!(
            effect_plan
                .commands
                .iter()
                .all(|command| command.working_directory == worktree_root.to_string_lossy())
        );
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn isolated_plan_blocks_existing_worktree_target() -> std::result::Result<(), String> {
        let root = create_test_directory("isolated_plan_blocks_existing_worktree_target")?;
        initialize_git_repository_with_commit(&root)?;
        let worktree_root = root.with_extension("worktree-existing");
        let _ = fs::remove_dir_all(&worktree_root);
        fs::create_dir_all(&worktree_root).map_err(|error| error.to_string())?;
        let effects = vec![Effect::WriteUpdateBranch {
            branch_name: "changebot/serde-1.0.1".to_owned(),
            updates: vec![sample_cargo_update()],
        }];

        let execution_plan = build_isolated_git_worktree_execution_plan(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
            GitWorktreeIsolationRequest {
                worktree_root: worktree_root.clone(),
                base_ref: "HEAD".to_owned(),
                cleanup_on_completion: true,
            },
        )
        .map_err(|error| error.to_string())?;

        assert_eq!(execution_plan.preflight.status, PreflightStatus::Blocked);
        assert!(execution_plan.preflight.checks.iter().any(|check| {
            check.name == "worktree_absent" && check.status == PreflightCheckStatus::Fail
        }));
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        fs::remove_dir_all(worktree_root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn command_runner_executes_setup_effect_and_cleanup() -> std::result::Result<(), String> {
        let root = create_test_directory("command_runner_executes_setup_effect_and_cleanup")?;
        let plan = ready_test_plan(
            &root,
            vec![test_shell_command(&root, "printf setup > setup.txt", true)],
            vec![ExecutableEffectPlan {
                effect_index: 0,
                effect_kind: "RunChecks".to_owned(),
                commands: vec![test_shell_command(
                    &root,
                    "printf effect > effect.txt",
                    true,
                )],
                deferred_reason: None,
                change_request_draft: None,
            }],
            vec![test_shell_command(
                &root,
                "printf cleanup > cleanup.txt",
                true,
            )],
        );

        let report =
            execute_command_execution_plan(&plan, CommandRunnerLimits::conservative_default())
                .map_err(|error| error.to_string())?;

        assert_eq!(report.status, CommandExecutionRunStatus::Succeeded);
        assert_eq!(report.results.len(), 3);
        assert!(root.join("setup.txt").is_file());
        assert!(root.join("effect.txt").is_file());
        assert!(root.join("cleanup.txt").is_file());
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn command_runner_summarizes_isolated_workspace_diff_before_cleanup()
    -> std::result::Result<(), String> {
        let root = create_test_directory("command_runner_summarizes_isolated_workspace_diff")?;
        initialize_git_repository_with_commit(&root)?;
        fs::write(root.join("Cargo.lock"), "lock = 0\n").map_err(|error| error.to_string())?;
        run_git(&root, &["add", "Cargo.lock"])?;
        run_git(
            &root,
            &[
                "-c",
                "user.name=Changebot Test",
                "-c",
                "user.email=changebot@example.invalid",
                "commit",
                "-q",
                "-m",
                "add lockfile fixture",
            ],
        )?;
        let worktree_root = root.with_extension("summary-worktree");
        let _ = fs::remove_dir_all(&worktree_root);
        let plan = ready_isolated_test_plan(
            &root,
            &worktree_root,
            vec![ExecutableEffectPlan {
                effect_index: 3,
                effect_kind: "WriteUpdateBranch".to_owned(),
                commands: vec![test_shell_command(
                    &worktree_root,
                    "printf 'lock = 1\\n' > Cargo.lock",
                    true,
                )],
                deferred_reason: None,
                change_request_draft: None,
            }],
            true,
        );

        let report =
            execute_command_execution_plan(&plan, CommandRunnerLimits::conservative_default())
                .map_err(|error| error.to_string())?;

        assert_eq!(report.status, CommandExecutionRunStatus::Succeeded);
        let Some(summary) = report.workspace_summary else {
            return Err("missing workspace summary".to_owned());
        };
        assert_eq!(summary.changed_file_count, 1);
        assert_eq!(summary.changed_files, vec!["Cargo.lock".to_owned()]);
        assert!(summary.diff_stat.contains("Cargo.lock"));
        assert!(!worktree_root.exists());
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn isolated_execution_runs_real_cargo_update_and_checks() -> std::result::Result<(), String> {
        let fixture = create_local_git_cargo_update_fixture()?;
        let worktree_root = fixture.app_root.with_extension("cargo-update-worktree");
        let _ = fs::remove_dir_all(&worktree_root);
        let mut update = sample_cargo_update();
        update.dependency.value = "dep-fixture".to_owned();
        update.current_version.value = fixture.old_revision.clone();
        update.target_version.value = fixture.new_revision.clone();
        let effects = vec![
            Effect::WriteUpdateBranch {
                branch_name: "changebot/dep-fixture-git".to_owned(),
                updates: vec![update],
            },
            Effect::RunChecks {
                branch_name: "changebot/dep-fixture-git".to_owned(),
                checks: vec![CheckCommand {
                    command: "cargo check --manifest-path Cargo.toml --offline".to_owned(),
                }],
            },
            Effect::OpenChangeRequest {
                draft: ChangeRequestDraft {
                    title: "Update dep-fixture".to_owned(),
                    body: "Generated by changebot.".to_owned(),
                    branch_name: "changebot/dep-fixture-git".to_owned(),
                    mode: PublicationMode::DraftChangeRequest,
                },
            },
        ];
        let execution_plan = build_isolated_git_worktree_execution_plan(
            &fixture.app_root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
            GitWorktreeIsolationRequest {
                worktree_root: worktree_root.clone(),
                base_ref: "HEAD".to_owned(),
                cleanup_on_completion: true,
            },
        )
        .map_err(|error| error.to_string())?;

        let report = execute_command_execution_plan(
            &execution_plan,
            CommandRunnerLimits::conservative_default(),
        )
        .map_err(|error| error.to_string())?;

        assert_eq!(report.status, CommandExecutionRunStatus::Succeeded);
        assert!(report.results.iter().any(|result| {
            result.phase == CommandExecutionPhase::Effect
                && result.result.command.program == "cargo"
                && result.result.command.args.iter().any(|arg| arg == "update")
        }));
        assert!(report.results.iter().any(|result| {
            result.phase == CommandExecutionPhase::Effect
                && result.result.command.description.contains("run checks")
        }));
        let Some(summary) = report.workspace_summary else {
            return Err("missing workspace summary".to_owned());
        };
        assert_eq!(summary.changed_file_count, 1);
        assert_eq!(summary.changed_files, vec!["Cargo.lock".to_owned()]);
        assert!(summary.diff_stat.contains("Cargo.lock"));
        let Some(prepared_commit) = report.prepared_commit.as_ref() else {
            return Err("missing prepared git commit".to_owned());
        };
        assert_eq!(prepared_commit.branch_name, "changebot/dep-fixture-git");
        assert_eq!(prepared_commit.committed_file_count, 1);
        assert_eq!(prepared_commit.subject, "changebot: Update dep-fixture");
        assert_eq!(prepared_commit.commit_id.len(), 40);
        assert!(prepared_commit.pushed_ref.is_none());
        assert_eq!(report.change_request_drafts.len(), 1);
        let Some(draft) = report.change_request_drafts.first() else {
            return Err("missing prepared change request draft".to_owned());
        };
        assert_eq!(draft.title, "Update dep-fixture");
        assert_eq!(draft.branch_name, "changebot/dep-fixture-git");
        assert_eq!(draft.changed_file_count, 1);
        assert_eq!(
            draft.commit_id.as_deref(),
            Some(prepared_commit.commit_id.as_str())
        );
        assert_eq!(
            draft.prepared_branch_name.as_deref(),
            Some("changebot/dep-fixture-git")
        );
        assert!(draft.body.contains("Verified workspace summary"));
        assert!(!worktree_root.exists());
        fs::remove_dir_all(fixture.app_root).map_err(|error| error.to_string())?;
        fs::remove_dir_all(fixture.dependency_root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn isolated_execution_pushes_prepared_branch_when_requested() -> std::result::Result<(), String>
    {
        let root = create_test_directory("isolated_execution_pushes_prepared_branch")?;
        initialize_git_repository_with_commit(&root)?;
        let remote_root =
            create_test_directory("isolated_execution_pushes_prepared_branch_remote")?;
        fs::remove_dir_all(&remote_root).map_err(|error| error.to_string())?;
        run_git_init_bare(&remote_root)?;
        run_git(
            &root,
            &["remote", "add", "origin", &remote_root.to_string_lossy()],
        )?;
        let worktree_root = root.with_extension("push-worktree");
        let _ = fs::remove_dir_all(&worktree_root);
        let mut plan = ready_isolated_test_plan(
            &root,
            &worktree_root,
            vec![ExecutableEffectPlan {
                effect_index: 7,
                effect_kind: "PrepareChangeRequestDraft".to_owned(),
                commands: vec![
                    ExecutableCommand {
                        program: "git".to_owned(),
                        args: vec![
                            "checkout".to_owned(),
                            "-B".to_owned(),
                            "changebot/pushed".to_owned(),
                        ],
                        working_directory: worktree_root.to_string_lossy().into_owned(),
                        description: "test create update branch".to_owned(),
                        mutates_workspace: true,
                    },
                    test_shell_command(
                        &worktree_root,
                        "printf 'updated fixture\\n' > README.md",
                        true,
                    ),
                ],
                deferred_reason: None,
                change_request_draft: Some(ChangeRequestDraft {
                    title: "Update pushed fixture".to_owned(),
                    body: "Generated by changebot.".to_owned(),
                    branch_name: "changebot/pushed".to_owned(),
                    mode: PublicationMode::DraftChangeRequest,
                }),
            }],
            true,
        );
        plan.git_push = Some(GitPushPlan {
            remote: "origin".to_owned(),
        });

        let report =
            execute_command_execution_plan(&plan, CommandRunnerLimits::conservative_default())
                .map_err(|error| error.to_string())?;

        assert_eq!(report.status, CommandExecutionRunStatus::Succeeded);
        let Some(commit) = report.prepared_commit.as_ref() else {
            return Err("missing prepared commit".to_owned());
        };
        let Some(push) = commit.pushed_ref.as_ref() else {
            return Err("missing pushed ref".to_owned());
        };
        assert_eq!(push.remote, "origin");
        assert_eq!(push.ref_name, "refs/heads/changebot/pushed");
        assert_eq!(push.commit_id, commit.commit_id);
        let remote_commit =
            git_stdout(&remote_root, &["rev-parse", "refs/heads/changebot/pushed"])?;
        assert_eq!(remote_commit, commit.commit_id);
        let Some(draft) = report.change_request_drafts.first() else {
            return Err("missing prepared draft".to_owned());
        };
        assert_eq!(
            draft.pushed_ref.as_deref(),
            Some("refs/heads/changebot/pushed")
        );
        assert!(!worktree_root.exists());
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        fs::remove_dir_all(remote_root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn isolated_patch_series_execution_prepares_manual_review_commit()
    -> std::result::Result<(), String> {
        let root =
            create_test_directory("isolated_patch_series_execution_prepares_manual_review_commit")?;
        initialize_git_repository_with_commit(&root)?;
        let worktree_root = root.with_extension("patch-series-worktree");
        let _ = fs::remove_dir_all(&worktree_root);
        let plan = ready_isolated_test_plan(
            &root,
            &worktree_root,
            vec![
                ExecutableEffectPlan {
                    effect_index: 0,
                    effect_kind: "WriteUpdateBranch".to_owned(),
                    commands: vec![
                        ExecutableCommand {
                            program: "git".to_owned(),
                            args: vec![
                                "checkout".to_owned(),
                                "-B".to_owned(),
                                "changebot/local-review".to_owned(),
                            ],
                            working_directory: worktree_root.to_string_lossy().into_owned(),
                            description: "test create local review branch".to_owned(),
                            mutates_workspace: true,
                        },
                        test_shell_command(
                            &worktree_root,
                            "printf 'manual review fixture\\n' > README.md",
                            true,
                        ),
                    ],
                    deferred_reason: None,
                    change_request_draft: None,
                },
                ExecutableEffectPlan {
                    effect_index: 1,
                    effect_kind: "RunChecks".to_owned(),
                    commands: vec![test_shell_command(&worktree_root, "true", false)],
                    deferred_reason: None,
                    change_request_draft: None,
                },
                ExecutableEffectPlan {
                    effect_index: 2,
                    effect_kind: "ProducePatchSeries".to_owned(),
                    commands: vec![ExecutableCommand {
                        program: "git".to_owned(),
                        args: vec![
                            "diff".to_owned(),
                            "--binary".to_owned(),
                            "--output".to_owned(),
                            worktree_root
                                .join("changebot-local-review.patch")
                                .to_string_lossy()
                                .into_owned(),
                        ],
                        working_directory: worktree_root.to_string_lossy().into_owned(),
                        description: "write patch series for `changebot/local-review`".to_owned(),
                        mutates_workspace: false,
                    }],
                    deferred_reason: None,
                    change_request_draft: None,
                },
            ],
            false,
        );

        let report =
            execute_command_execution_plan(&plan, CommandRunnerLimits::conservative_default())
                .map_err(|error| error.to_string())?;

        assert_eq!(report.status, CommandExecutionRunStatus::Succeeded);
        let Some(summary) = report.workspace_summary.as_ref() else {
            return Err("missing local Git workspace summary".to_owned());
        };
        assert_eq!(summary.changed_files, vec!["README.md".to_owned()]);
        let Some(commit) = report.prepared_commit.as_ref() else {
            return Err("missing local Git prepared commit".to_owned());
        };
        assert_eq!(commit.branch_name, "changebot/local-review");
        assert_eq!(commit.committed_file_count, 1);
        assert_eq!(
            commit.subject,
            "changebot: prepare patch series for changebot/local-review"
        );
        assert!(report.change_request_drafts.is_empty());
        let committed_files = git_stdout(
            &worktree_root,
            &["show", "--name-only", "--format=", "HEAD"],
        )?;
        assert!(committed_files.lines().any(|file| file == "README.md"));
        assert!(
            !committed_files
                .lines()
                .any(|file| file == "changebot-local-review.patch"),
            "patch-series artifact must not be committed into the update branch"
        );
        let worktree_status = git_stdout(&worktree_root, &["status", "--short"])?;
        assert!(
            worktree_status.contains("?? changebot-local-review.patch"),
            "patch-series artifact should remain local/untracked"
        );
        run_git(
            &root,
            &[
                "worktree",
                "remove",
                "--force",
                &worktree_root.to_string_lossy(),
            ],
        )?;
        assert!(!worktree_root.exists());
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn rejects_commit_preparation_for_multiple_draft_branches() -> std::result::Result<(), String> {
        let root = create_test_directory("rejects_commit_preparation_for_multiple_draft_branches")?;
        let plan = ready_isolated_test_plan(
            &root,
            &root.with_extension("multi-branch-worktree"),
            vec![
                ExecutableEffectPlan {
                    effect_index: 0,
                    effect_kind: "PrepareChangeRequestDraft".to_owned(),
                    commands: Vec::new(),
                    deferred_reason: None,
                    change_request_draft: Some(ChangeRequestDraft {
                        title: "Update first".to_owned(),
                        body: "Generated by changebot.".to_owned(),
                        branch_name: "changebot/first".to_owned(),
                        mode: PublicationMode::DraftChangeRequest,
                    }),
                },
                ExecutableEffectPlan {
                    effect_index: 1,
                    effect_kind: "PrepareChangeRequestDraft".to_owned(),
                    commands: Vec::new(),
                    deferred_reason: None,
                    change_request_draft: Some(ChangeRequestDraft {
                        title: "Update second".to_owned(),
                        body: "Generated by changebot.".to_owned(),
                        branch_name: "changebot/second".to_owned(),
                        mode: PublicationMode::DraftChangeRequest,
                    }),
                },
            ],
            false,
        );
        let summary = WorkspaceMutationSummary {
            root: root.to_string_lossy().into_owned(),
            changed_file_count: 1,
            changed_files: vec!["Cargo.lock".to_owned()],
            diff_stat: " Cargo.lock | 2 +-".to_owned(),
            diff_stat_bytes: 19,
        };

        let result = prepare_isolated_git_commit(
            &plan,
            Some(&summary),
            CommandRunnerLimits::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "prepared_artifact.branch_name",
                ..
            })
        ));
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn rejects_credential_bearing_push_remote() -> std::result::Result<(), String> {
        let root = create_test_directory("rejects_credential_bearing_push_remote")?;
        initialize_git_repository_with_commit(&root)?;
        let result = build_isolated_git_worktree_execution_plan_with_push(
            &root,
            &[],
            ExecutablePlanLimits::conservative_default(),
            GitWorktreeIsolationRequest {
                worktree_root: root.with_extension("bad-remote-worktree"),
                base_ref: "HEAD".to_owned(),
                cleanup_on_completion: true,
            },
            GitPushRequest {
                remote: "https://token@example.invalid/repo.git".to_owned(),
            },
        );
        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "git_push.remote",
                ..
            })
        ));
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn command_runner_blocks_when_preflight_blocked() -> std::result::Result<(), String> {
        let root = create_test_directory("command_runner_blocks_when_preflight_blocked")?;
        let mut plan = ready_test_plan(
            &root,
            Vec::new(),
            vec![ExecutableEffectPlan {
                effect_index: 0,
                effect_kind: "RunChecks".to_owned(),
                commands: vec![test_shell_command(
                    &root,
                    "printf should-not-run > blocked.txt",
                    true,
                )],
                deferred_reason: None,
                change_request_draft: None,
            }],
            Vec::new(),
        );
        plan.preflight.status = PreflightStatus::Blocked;

        let report =
            execute_command_execution_plan(&plan, CommandRunnerLimits::conservative_default())
                .map_err(|error| error.to_string())?;

        assert_eq!(report.status, CommandExecutionRunStatus::Blocked);
        assert!(report.results.is_empty());
        assert!(!root.join("blocked.txt").exists());
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn command_runner_runs_cleanup_after_effect_failure() -> std::result::Result<(), String> {
        let root = create_test_directory("command_runner_runs_cleanup_after_effect_failure")?;
        let plan = ready_test_plan(
            &root,
            Vec::new(),
            vec![ExecutableEffectPlan {
                effect_index: 7,
                effect_kind: "RunChecks".to_owned(),
                commands: vec![test_shell_command(&root, "exit 9", false)],
                deferred_reason: None,
                change_request_draft: None,
            }],
            vec![test_shell_command(
                &root,
                "printf cleanup > cleanup.txt",
                true,
            )],
        );

        let report =
            execute_command_execution_plan(&plan, CommandRunnerLimits::conservative_default())
                .map_err(|error| error.to_string())?;

        assert_eq!(report.status, CommandExecutionRunStatus::Failed);
        assert_eq!(report.results.len(), 2);
        let Some(failure_result) = report.results.first() else {
            return Err("missing failure result".to_owned());
        };
        let Some(cleanup_result) = report.results.get(1) else {
            return Err("missing cleanup result".to_owned());
        };
        assert_eq!(failure_result.result.status, CommandExecutionStatus::Failed);
        assert_eq!(cleanup_result.phase, CommandExecutionPhase::Cleanup);
        assert!(root.join("cleanup.txt").is_file());
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn command_runner_enforces_output_caps() -> std::result::Result<(), String> {
        let root = create_test_directory("command_runner_enforces_output_caps")?;
        let plan = ready_test_plan(
            &root,
            Vec::new(),
            vec![ExecutableEffectPlan {
                effect_index: 0,
                effect_kind: "RunChecks".to_owned(),
                commands: vec![test_shell_command(&root, "printf abcdef", false)],
                deferred_reason: None,
                change_request_draft: None,
            }],
            Vec::new(),
        );
        let limits = CommandRunnerLimits {
            max_commands: 8,
            max_stdout_bytes: 3,
            max_stderr_bytes: 16,
            timeout_ms: 10_000,
        };

        let report =
            execute_command_execution_plan(&plan, limits).map_err(|error| error.to_string())?;

        assert_eq!(report.status, CommandExecutionRunStatus::Failed);
        let Some(output_result) = report.results.first() else {
            return Err("missing output result".to_owned());
        };
        assert_eq!(
            output_result.result.status,
            CommandExecutionStatus::OutputExceeded
        );
        assert_eq!(output_result.result.stdout, "abc");
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn command_runner_times_out_and_runs_cleanup() -> std::result::Result<(), String> {
        let root = create_test_directory("command_runner_times_out_and_runs_cleanup")?;
        let plan = ready_test_plan(
            &root,
            Vec::new(),
            vec![ExecutableEffectPlan {
                effect_index: 0,
                effect_kind: "RunChecks".to_owned(),
                commands: vec![test_shell_command(&root, "sleep 1", false)],
                deferred_reason: None,
                change_request_draft: None,
            }],
            vec![test_shell_command(
                &root,
                "printf cleanup > cleanup.txt",
                true,
            )],
        );
        let limits = CommandRunnerLimits {
            max_commands: 8,
            max_stdout_bytes: 128,
            max_stderr_bytes: 128,
            timeout_ms: 20,
        };

        let report =
            execute_command_execution_plan(&plan, limits).map_err(|error| error.to_string())?;

        assert_eq!(report.status, CommandExecutionRunStatus::Failed);
        let Some(timeout_result) = report.results.first() else {
            return Err("missing timeout result".to_owned());
        };
        assert_eq!(
            timeout_result.result.status,
            CommandExecutionStatus::TimedOut
        );
        assert!(root.join("cleanup.txt").is_file());
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn plans_check_commands_and_prepares_change_request_drafts() -> std::result::Result<(), String>
    {
        let root =
            create_test_directory("plans_check_commands_and_prepares_change_request_drafts")?;
        let effects = vec![
            Effect::RunChecks {
                branch_name: "changebot/check".to_owned(),
                checks: vec![CheckCommand {
                    command: "cargo check --workspace --all-targets".to_owned(),
                }],
            },
            Effect::OpenChangeRequest {
                draft: changebot_core::ChangeRequestDraft {
                    title: "Update serde".to_owned(),
                    body: "Generated by changebot.".to_owned(),
                    branch_name: "changebot/check".to_owned(),
                    mode: PublicationMode::PatchSeries,
                },
            },
        ];

        let plans = plan_executable_effects(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        )
        .map_err(|error| error.to_string())?;

        assert_eq!(plans.len(), 2);
        let Some(check_plan) = plans.first() else {
            return Err("missing check plan".to_owned());
        };
        assert_eq!(check_plan.commands.len(), 1);
        let Some(check_command) = check_plan.commands.first() else {
            return Err("missing check command".to_owned());
        };
        assert_eq!(check_command.program, "cargo");
        assert_eq!(
            check_command.args,
            vec![
                "check".to_owned(),
                "--workspace".to_owned(),
                "--all-targets".to_owned()
            ]
        );
        let Some(forge_plan) = plans.get(1) else {
            return Err("missing forge plan".to_owned());
        };
        assert_eq!(forge_plan.effect_kind, "PrepareChangeRequestDraft");
        assert!(forge_plan.commands.is_empty());
        assert!(forge_plan.deferred_reason.is_none());
        assert!(forge_plan.change_request_draft.is_some());

        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn rejects_shell_metacharacters_in_check_commands() -> std::result::Result<(), String> {
        let root = create_test_directory("rejects_shell_metacharacters_in_check_commands")?;
        let effects = vec![Effect::RunChecks {
            branch_name: "changebot/check".to_owned(),
            checks: vec![CheckCommand {
                command: "cargo test; rm -rf target".to_owned(),
            }],
        }];

        let result = plan_executable_effects(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        );

        assert!(result.is_err());
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    struct LocalCargoUpdateFixture {
        app_root: PathBuf,
        dependency_root: PathBuf,
        old_revision: String,
        new_revision: String,
    }

    fn create_local_git_cargo_update_fixture()
    -> std::result::Result<LocalCargoUpdateFixture, String> {
        let dependency_root = create_test_directory("local_git_dependency_fixture")?;
        let app_root = create_test_directory("local_git_app_fixture")?;
        let old_revision = initialize_dependency_fixture(&dependency_root)?;
        let new_revision = update_dependency_fixture(&dependency_root)?;
        run_git(&dependency_root, &["checkout", "-q", &old_revision])?;
        initialize_app_fixture(&app_root, &dependency_root)?;
        run_git(&dependency_root, &["checkout", "-q", &new_revision])?;
        Ok(LocalCargoUpdateFixture {
            app_root,
            dependency_root,
            old_revision,
            new_revision,
        })
    }

    fn initialize_dependency_fixture(root: &Path) -> std::result::Result<String, String> {
        fs::create_dir_all(root.join("src")).map_err(|error| error.to_string())?;
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"dep-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[lib]\npath = \"src/lib.rs\"\n",
        )
        .map_err(|error| error.to_string())?;
        fs::write(root.join("src/lib.rs"), "pub fn value() -> u32 { 1 }\n")
            .map_err(|error| error.to_string())?;
        initialize_git_repository(root)?;
        run_git(root, &["add", "."])?;
        commit_fixture(root, "initial dependency fixture")?;
        git_stdout(root, &["rev-parse", "HEAD"])
    }

    fn update_dependency_fixture(root: &Path) -> std::result::Result<String, String> {
        fs::write(root.join("src/lib.rs"), "pub fn value() -> u32 { 2 }\n")
            .map_err(|error| error.to_string())?;
        run_git(root, &["add", "src/lib.rs"])?;
        commit_fixture(root, "update dependency fixture")?;
        git_stdout(root, &["rev-parse", "HEAD"])
    }

    fn initialize_app_fixture(
        app_root: &Path,
        dependency_root: &Path,
    ) -> std::result::Result<(), String> {
        fs::create_dir_all(app_root.join("src")).map_err(|error| error.to_string())?;
        fs::write(
            app_root.join("Cargo.toml"),
            format!(
                "[package]\nname = \"app-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\ndep-fixture = {{ git = \"file://{}\" }}\n",
                dependency_root.display()
            ),
        )
        .map_err(|error| error.to_string())?;
        fs::write(
            app_root.join("src/lib.rs"),
            "pub fn app_value() -> u32 { dep_fixture::value() }\n",
        )
        .map_err(|error| error.to_string())?;
        run_cargo(app_root, &["generate-lockfile"])?;
        initialize_git_repository(app_root)?;
        run_git(app_root, &["add", "."])?;
        commit_fixture(app_root, "initial app fixture")
    }

    fn commit_fixture(root: &Path, message: &str) -> std::result::Result<(), String> {
        run_git(
            root,
            &[
                "-c",
                "user.name=Changebot Test",
                "-c",
                "user.email=changebot@example.invalid",
                "commit",
                "-q",
                "-m",
                message,
            ],
        )
    }

    fn run_cargo(root: &Path, args: &[&str]) -> std::result::Result<(), String> {
        let output = Command::new("cargo")
            .current_dir(root)
            .args(args)
            .output()
            .map_err(|error| error.to_string())?;
        if output.status.success() {
            return Ok(());
        }
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }

    fn sample_cargo_update() -> UpdateCandidate {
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

    fn sample_nix_update() -> UpdateCandidate {
        UpdateCandidate {
            dependency: DependencyName {
                value: "nixpkgs".to_owned(),
            },
            ecosystem: Ecosystem::Nix,
            manifest_path: "flake.nix".to_owned(),
            current_version: VersionText {
                value: "0123456789abcdef0123456789abcdef01234567".to_owned(),
            },
            target_version: VersionText {
                value: "89abcdef0123456789abcdef0123456789abcdef".to_owned(),
            },
            update_kind: UpdateKind::Patch,
            risk: RiskLevel::Low,
        }
    }

    fn create_test_directory(name: &str) -> std::result::Result<PathBuf, String> {
        let id = NEXT_TEST_DIRECTORY_ID.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("changebot-{name}-{}-{id}", std::process::id()));
        if root.exists() {
            fs::remove_dir_all(&root).map_err(|error| error.to_string())?;
        }
        fs::create_dir_all(&root).map_err(|error| error.to_string())?;
        Ok(root)
    }

    fn ready_test_plan(
        root: &Path,
        setup_commands: Vec<ExecutableCommand>,
        effects: Vec<ExecutableEffectPlan>,
        cleanup_commands: Vec<ExecutableCommand>,
    ) -> CommandExecutionPlan {
        let command_count = setup_commands
            .len()
            .saturating_add(cleanup_commands.len())
            .saturating_add(
                effects
                    .iter()
                    .map(|effect| effect.commands.len())
                    .sum::<usize>(),
            );
        CommandExecutionPlan {
            preflight: WorkspacePreflightReport {
                status: PreflightStatus::Ready,
                root: root.to_string_lossy().into_owned(),
                command_count: u32::try_from(command_count).unwrap_or(u32::MAX),
                mutating_command_count: u32::try_from(command_count).unwrap_or(u32::MAX),
                checks: Vec::new(),
            },
            setup_commands,
            effects,
            cleanup_commands,
            isolation: None,
            git_push: None,
        }
    }

    fn ready_isolated_test_plan(
        root: &Path,
        worktree_root: &Path,
        effects: Vec<ExecutableEffectPlan>,
        cleanup_on_completion: bool,
    ) -> CommandExecutionPlan {
        let setup_commands = vec![ExecutableCommand {
            program: "git".to_owned(),
            args: vec![
                "worktree".to_owned(),
                "add".to_owned(),
                "--detach".to_owned(),
                worktree_root.to_string_lossy().into_owned(),
                "HEAD".to_owned(),
            ],
            working_directory: root.to_string_lossy().into_owned(),
            description: "test create isolated Git worktree".to_owned(),
            mutates_workspace: true,
        }];
        let cleanup_commands = if cleanup_on_completion {
            vec![ExecutableCommand {
                program: "git".to_owned(),
                args: vec![
                    "worktree".to_owned(),
                    "remove".to_owned(),
                    "--force".to_owned(),
                    worktree_root.to_string_lossy().into_owned(),
                ],
                working_directory: root.to_string_lossy().into_owned(),
                description: "test remove isolated Git worktree".to_owned(),
                mutates_workspace: true,
            }]
        } else {
            Vec::new()
        };
        let mut plan = ready_test_plan(root, setup_commands, effects, cleanup_commands);
        plan.isolation = Some(GitWorktreeIsolationPlan {
            source_root: root.to_string_lossy().into_owned(),
            worktree_root: worktree_root.to_string_lossy().into_owned(),
            base_ref: "HEAD".to_owned(),
            cleanup_on_completion,
        });
        plan
    }

    fn test_shell_command(
        root: &Path,
        command: &str,
        mutates_workspace: bool,
    ) -> ExecutableCommand {
        ExecutableCommand {
            program: "sh".to_owned(),
            args: vec!["-c".to_owned(), command.to_owned()],
            working_directory: root.to_string_lossy().into_owned(),
            description: "test shell command".to_owned(),
            mutates_workspace,
        }
    }

    fn initialize_git_repository(root: &Path) -> std::result::Result<(), String> {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .arg("init")
            .arg("-q")
            .output()
            .map_err(|error| error.to_string())?;
        if output.status.success() {
            return Ok(());
        }
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }

    fn run_git_init_bare(root: &Path) -> std::result::Result<(), String> {
        let output = Command::new("git")
            .arg("init")
            .arg("--bare")
            .arg("-q")
            .arg(root)
            .output()
            .map_err(|error| error.to_string())?;
        if output.status.success() {
            return Ok(());
        }
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }

    fn initialize_git_repository_with_commit(root: &Path) -> std::result::Result<(), String> {
        initialize_git_repository(root)?;
        fs::write(root.join("README.md"), "fixture\n").map_err(|error| error.to_string())?;
        run_git(root, &["add", "README.md"])?;
        run_git(
            root,
            &[
                "-c",
                "user.name=Changebot Test",
                "-c",
                "user.email=changebot@example.invalid",
                "commit",
                "-q",
                "-m",
                "initial fixture",
            ],
        )?;
        Ok(())
    }

    fn git_stdout(root: &Path, args: &[&str]) -> std::result::Result<String, String> {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .map_err(|error| error.to_string())?;
        if output.status.success() {
            return Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned());
        }
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }

    fn run_git(root: &Path, args: &[&str]) -> std::result::Result<(), String> {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .map_err(|error| error.to_string())?;
        if output.status.success() {
            return Ok(());
        }
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}
