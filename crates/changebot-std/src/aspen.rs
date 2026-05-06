use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::thread::{JoinHandle, sleep, spawn};
use std::time::{Duration, Instant};

use changebot_core::{
    ChangeRequestDraft, Error, ForgeCapabilities, ProviderNativeObjectKind,
    ProviderObjectIdMappingEvidence, PublicationMode, RepositoryRef, Result, ReviewCommentDraft,
    ReviewPatchDraft, ReviewSummaryDraft, UpdateCandidate,
};
use serde::{Deserialize, Serialize};

use crate::shell::{
    ChangeRequestResult, ForgeClient, PatchSeriesResult, ReviewCommentResult,
    ReviewSubmissionResult,
};

const DEFAULT_MAX_PATCH_HANDLE_BYTES: u32 = 512;
const DEFAULT_MAX_DIAGNOSTIC_BYTES: u32 = 512;
const DEFAULT_PATCH_COMMAND_TIMEOUT_SECS: u64 = 30;
const DEFAULT_PATCH_COMMAND_OUTPUT_BYTES: u32 = 4096;
const POLL_INTERVAL_MS: u64 = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AspenAdapterConfig {
    pub repository_id: String,
    pub provider_endpoint: String,
    pub base_git_sha1: String,
    pub head_git_sha1: String,
    pub base_mapping: ProviderObjectIdMappingEvidence,
    pub head_mapping: ProviderObjectIdMappingEvidence,
    pub max_patch_handle_bytes: u32,
    pub max_diagnostic_bytes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AspenPatchCreateRequest {
    pub repository_id: String,
    pub title: String,
    pub body: String,
    pub base_branch: String,
    pub head_branch: String,
    pub base_git_sha1: String,
    pub head_git_sha1: String,
    pub base_aspen_blake3: String,
    pub head_aspen_blake3: String,
    pub mapping_provenance: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AspenPatchCreateResponse {
    pub patch_id: String,
    pub handle: String,
    pub diagnostic: String,
}

pub trait AspenPatchPublisher {
    fn create_patch(&self, request: &AspenPatchCreateRequest) -> Result<AspenPatchCreateResponse>;
}

pub struct AspenForgeClient<T> {
    pub config: AspenAdapterConfig,
    pub publisher: T,
}

impl<T> AspenForgeClient<T> {
    pub const fn new(config: AspenAdapterConfig, publisher: T) -> Self {
        Self { config, publisher }
    }
}

impl<T: AspenPatchPublisher> ForgeClient for AspenForgeClient<T> {
    fn capabilities(&self, repository: &RepositoryRef) -> Result<ForgeCapabilities> {
        self.validate_repository(repository)?;
        Ok(ForgeCapabilities::aspen_patch_forge())
    }

    fn open_change_request(
        &self,
        repository: &RepositoryRef,
        draft: &ChangeRequestDraft,
    ) -> Result<ChangeRequestResult> {
        self.validate_repository(repository)?;
        self.config.validate()?;
        validate_text("aspen_patch.title", &draft.title)?;
        validate_text("aspen_patch.body", &draft.body)?;
        validate_text("aspen_patch.head_branch", &draft.branch_name)?;
        if draft.mode != PublicationMode::DraftChangeRequest {
            return Err(Error::CapabilityMismatch {
                capability: "aspen_draft_patch_cob",
            });
        }

        let request = AspenPatchCreateRequest {
            repository_id: self.config.repository_id.clone(),
            title: draft.title.clone(),
            body: draft.body.clone(),
            base_branch: repository.default_branch.value.clone(),
            head_branch: draft.branch_name.clone(),
            base_git_sha1: self.config.base_git_sha1.clone(),
            head_git_sha1: self.config.head_git_sha1.clone(),
            base_aspen_blake3: self.config.base_mapping.target_object_id.clone(),
            head_aspen_blake3: self.config.head_mapping.target_object_id.clone(),
            mapping_provenance: vec![
                self.config.base_mapping.provenance.clone(),
                self.config.head_mapping.provenance.clone(),
            ],
        };
        let response = self.publisher.create_patch(&request)?;
        validate_text("aspen_patch.patch_id", &response.patch_id)?;
        validate_bounded_text(
            "aspen_patch.handle",
            &response.handle,
            self.config.max_patch_handle_bytes,
        )?;
        validate_bounded_text(
            "aspen_patch.diagnostic",
            &response.diagnostic,
            self.config.max_diagnostic_bytes,
        )?;

        Ok(ChangeRequestResult {
            id: response.patch_id,
            url: response.handle,
            is_draft: true,
        })
    }

    fn publish_patch_series(
        &self,
        _repository: &RepositoryRef,
        _branch_name: &str,
        _updates: &[UpdateCandidate],
    ) -> Result<PatchSeriesResult> {
        Err(Error::CapabilityMismatch {
            capability: "patch_series",
        })
    }

    fn post_review_comment(
        &self,
        _repository: &RepositoryRef,
        _comment: &ReviewCommentDraft,
    ) -> Result<ReviewCommentResult> {
        Err(Error::CapabilityMismatch {
            capability: "inline_review_comments",
        })
    }

    fn submit_review(
        &self,
        _repository: &RepositoryRef,
        _summary: &ReviewSummaryDraft,
    ) -> Result<ReviewSubmissionResult> {
        Err(Error::CapabilityMismatch {
            capability: "review_submission",
        })
    }

    fn publish_review_patch(
        &self,
        _repository: &RepositoryRef,
        _patch: &ReviewPatchDraft,
    ) -> Result<PatchSeriesResult> {
        Err(Error::CapabilityMismatch {
            capability: "patch_series",
        })
    }
}

impl<T> AspenForgeClient<T> {
    fn validate_repository(&self, repository: &RepositoryRef) -> Result<()> {
        if repository.forge.provider_family() != changebot_core::ForgeProviderFamily::AspenForge {
            return Err(Error::InvalidPolicy {
                field: "aspen.repository.forge",
                reason: "Aspen provider requires ForgeKind::Aspen".to_owned(),
            });
        }
        validate_text("aspen.repository.owner", &repository.owner)?;
        validate_text("aspen.repository.name", &repository.name)?;
        validate_text(
            "aspen.repository.default_branch",
            &repository.default_branch.value,
        )
    }
}

impl AspenAdapterConfig {
    pub fn validate(&self) -> Result<()> {
        validate_text("aspen.repository_id", &self.repository_id)?;
        validate_text("aspen.provider_endpoint", &self.provider_endpoint)?;
        validate_hex_len("aspen.base_git_sha1", &self.base_git_sha1, 40)?;
        validate_hex_len("aspen.head_git_sha1", &self.head_git_sha1, 40)?;
        validate_positive("aspen.max_patch_handle_bytes", self.max_patch_handle_bytes)?;
        validate_positive("aspen.max_diagnostic_bytes", self.max_diagnostic_bytes)?;
        self.base_mapping
            .validate_git_sha1_to_aspen_blake3(&self.repository_id)?;
        self.head_mapping
            .validate_git_sha1_to_aspen_blake3(&self.repository_id)?;
        require_mapping_source(
            "aspen.base_mapping.source_object_id",
            &self.base_mapping,
            &self.base_git_sha1,
        )?;
        require_mapping_source(
            "aspen.head_mapping.source_object_id",
            &self.head_mapping,
            &self.head_git_sha1,
        )
    }
}

impl Default for AspenAdapterConfig {
    fn default() -> Self {
        Self {
            repository_id: String::new(),
            provider_endpoint: String::new(),
            base_git_sha1: String::new(),
            head_git_sha1: String::new(),
            base_mapping: ProviderObjectIdMappingEvidence {
                repository_id: String::new(),
                source_kind: ProviderNativeObjectKind::GitSha1,
                source_object_id: String::new(),
                target_kind: ProviderNativeObjectKind::AspenBlake3,
                target_object_id: String::new(),
                provenance: String::new(),
            },
            head_mapping: ProviderObjectIdMappingEvidence {
                repository_id: String::new(),
                source_kind: ProviderNativeObjectKind::GitSha1,
                source_object_id: String::new(),
                target_kind: ProviderNativeObjectKind::AspenBlake3,
                target_object_id: String::new(),
                provenance: String::new(),
            },
            max_patch_handle_bytes: DEFAULT_MAX_PATCH_HANDLE_BYTES,
            max_diagnostic_bytes: DEFAULT_MAX_DIAGNOSTIC_BYTES,
        }
    }
}

#[derive(Debug, Default)]
pub struct RecordingAspenPatchPublisher {
    next_id: Mutex<u32>,
    requests: Mutex<Vec<AspenPatchCreateRequest>>,
}

impl RecordingAspenPatchPublisher {
    pub fn requests(&self) -> Result<Vec<AspenPatchCreateRequest>> {
        let requests = self.requests.lock().map_err(|error| Error::InvalidPolicy {
            field: "aspen.publisher.requests",
            reason: error.to_string(),
        })?;
        Ok(requests.clone())
    }
}

impl AspenPatchPublisher for RecordingAspenPatchPublisher {
    fn create_patch(&self, request: &AspenPatchCreateRequest) -> Result<AspenPatchCreateResponse> {
        let mut next_id = self.next_id.lock().map_err(|error| Error::InvalidPolicy {
            field: "aspen.publisher.next_id",
            reason: error.to_string(),
        })?;
        *next_id += 1;
        let patch_id = format!("aspen-patch-{}", *next_id);
        let handle = format!("aspen://{}/patches/{patch_id}", request.repository_id);
        let mut requests = self.requests.lock().map_err(|error| Error::InvalidPolicy {
            field: "aspen.publisher.requests",
            reason: error.to_string(),
        })?;
        requests.push(request.clone());
        Ok(AspenPatchCreateResponse {
            patch_id,
            handle,
            diagnostic: "recorded by token-free Aspen fixture publisher".to_owned(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandAspenPatchPublisherConfig {
    pub program: String,
    pub args: Vec<String>,
    pub timeout_secs: u64,
    pub max_stdout_bytes: u32,
    pub max_stderr_bytes: u32,
}

impl CommandAspenPatchPublisherConfig {
    pub fn new(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            timeout_secs: DEFAULT_PATCH_COMMAND_TIMEOUT_SECS,
            max_stdout_bytes: DEFAULT_PATCH_COMMAND_OUTPUT_BYTES,
            max_stderr_bytes: DEFAULT_PATCH_COMMAND_OUTPUT_BYTES,
        }
    }

    fn validate(&self) -> Result<()> {
        validate_text("aspen.command.program", &self.program)?;
        validate_positive_u64("aspen.command.timeout_secs", self.timeout_secs)?;
        validate_positive("aspen.command.max_stdout_bytes", self.max_stdout_bytes)?;
        validate_positive("aspen.command.max_stderr_bytes", self.max_stderr_bytes)?;
        for arg in &self.args {
            validate_bounded_text("aspen.command.arg", arg, 4096)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct CommandAspenPatchPublisher {
    config: CommandAspenPatchPublisherConfig,
}

impl CommandAspenPatchPublisher {
    pub const fn new(config: CommandAspenPatchPublisherConfig) -> Self {
        Self { config }
    }
}

impl AspenPatchPublisher for CommandAspenPatchPublisher {
    fn create_patch(&self, request: &AspenPatchCreateRequest) -> Result<AspenPatchCreateResponse> {
        self.config.validate()?;
        let stdin = serde_json::to_string(request).map_err(|error| Error::InvalidPolicy {
            field: "aspen.command.stdin_json",
            reason: error.to_string(),
        })?;
        let output = run_aspen_command(&self.config, &stdin)?;
        if output.timed_out {
            return Err(Error::InvalidPolicy {
                field: "aspen.command.timeout",
                reason: "Aspen publisher command timed out".to_owned(),
            });
        }
        if output.exit_code != 0 {
            return Err(Error::InvalidPolicy {
                field: "aspen.command.exit_code",
                reason: format!(
                    "Aspen publisher command exited with {}; stderr: {}",
                    output.exit_code,
                    output.stderr.trim()
                ),
            });
        }
        let response: AspenPatchCreateResponse = serde_json::from_str(output.stdout.trim())
            .map_err(|error| Error::InvalidPolicy {
                field: "aspen.command.stdout_json",
                reason: format!("Aspen publisher output was not valid JSON: {error}"),
            })?;
        validate_text("aspen.command.patch_id", &response.patch_id)?;
        validate_text("aspen.command.handle", &response.handle)?;
        validate_text("aspen.command.diagnostic", &response.diagnostic)?;
        Ok(response)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AspenCommandOutput {
    exit_code: i32,
    stdout: String,
    stderr: String,
    timed_out: bool,
}

fn run_aspen_command(
    config: &CommandAspenPatchPublisherConfig,
    stdin_payload: &str,
) -> Result<AspenCommandOutput> {
    let mut child = Command::new(&config.program)
        .args(&config.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| Error::InvalidPolicy {
            field: "aspen.command.spawn",
            reason: format!("failed to spawn Aspen publisher command: {error}"),
        })?;

    let mut stdin = child.stdin.take().ok_or_else(|| Error::InvalidPolicy {
        field: "aspen.command.stdin",
        reason: "failed to open publisher stdin".to_owned(),
    })?;
    stdin
        .write_all(stdin_payload.as_bytes())
        .and_then(|()| stdin.flush())
        .map_err(|error| Error::InvalidPolicy {
            field: "aspen.command.stdin",
            reason: format!("failed to write publisher stdin: {error}"),
        })?;
    drop(stdin);

    let stdout = child.stdout.take().ok_or_else(|| Error::InvalidPolicy {
        field: "aspen.command.stdout",
        reason: "failed to open publisher stdout".to_owned(),
    })?;
    let stderr = child.stderr.take().ok_or_else(|| Error::InvalidPolicy {
        field: "aspen.command.stderr",
        reason: "failed to open publisher stderr".to_owned(),
    })?;
    let stdout_reader = spawn_bounded_reader(
        "aspen.command.stdout_bytes",
        stdout,
        config.max_stdout_bytes,
    );
    let stderr_reader = spawn_bounded_reader(
        "aspen.command.stderr_bytes",
        stderr,
        config.max_stderr_bytes,
    );

    let deadline = Instant::now() + Duration::from_secs(config.timeout_secs);
    let mut timed_out = false;
    let status = loop {
        match child.try_wait().map_err(|error| Error::InvalidPolicy {
            field: "aspen.command.wait",
            reason: format!("failed to wait for Aspen publisher command: {error}"),
        })? {
            Some(status) => break status,
            None if Instant::now() >= deadline => {
                timed_out = true;
                let _ = child.kill();
                break child.wait().map_err(|error| Error::InvalidPolicy {
                    field: "aspen.command.wait",
                    reason: format!("failed to wait for killed Aspen publisher command: {error}"),
                })?;
            }
            None => sleep(Duration::from_millis(POLL_INTERVAL_MS)),
        }
    };

    Ok(AspenCommandOutput {
        exit_code: status.code().unwrap_or(-1),
        stdout: join_reader("aspen.command.stdout_reader", stdout_reader)?,
        stderr: join_reader("aspen.command.stderr_reader", stderr_reader)?,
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
        reason: "command output reader panicked".to_owned(),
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
            actual: u32::try_from(bytes.len()).unwrap_or(u32::MAX),
            max: max_bytes,
        });
    }
    String::from_utf8(bytes).map_err(|error| Error::InvalidPolicy {
        field,
        reason: format!("command output was not UTF-8: {error}"),
    })
}

fn require_mapping_source(
    field: &'static str,
    mapping: &ProviderObjectIdMappingEvidence,
    expected_git_sha1: &str,
) -> Result<()> {
    if mapping.source_object_id != expected_git_sha1 {
        return Err(Error::InvalidPolicy {
            field,
            reason: "mapping source object id must match publication Git SHA-1 evidence".to_owned(),
        });
    }
    Ok(())
}

fn validate_text(field: &'static str, value: &str) -> Result<()> {
    validate_bounded_text(field, value, 4096)
}

fn validate_bounded_text(field: &'static str, value: &str, max_bytes: u32) -> Result<()> {
    validate_positive(field, max_bytes)?;
    if value.trim().is_empty() {
        return Err(Error::InvalidPolicy {
            field,
            reason: "value is required".to_owned(),
        });
    }
    let actual = u32::try_from(value.len()).map_err(|_error| Error::BoundExceeded {
        field,
        actual: u32::MAX,
        max: max_bytes,
    })?;
    if actual > max_bytes {
        return Err(Error::BoundExceeded {
            field,
            actual,
            max: max_bytes,
        });
    }
    Ok(())
}

fn validate_positive(field: &'static str, value: u32) -> Result<()> {
    if value == 0 {
        return Err(Error::InvalidBound { field });
    }
    Ok(())
}

fn validate_positive_u64(field: &'static str, value: u64) -> Result<()> {
    if value == 0 {
        return Err(Error::InvalidBound { field });
    }
    Ok(())
}

fn validate_hex_len(field: &'static str, value: &str, expected_len: usize) -> Result<()> {
    if value.len() != expected_len || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(Error::InvalidPolicy {
            field,
            reason: format!("value must be a {expected_len}-character hex object id"),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use changebot_core::{BranchName, ForgeKind};

    use super::*;

    #[test]
    fn creates_aspen_patch_from_neutral_change_request_with_mapping_evidence() -> Result<()> {
        let publisher = RecordingAspenPatchPublisher::default();
        let client = AspenForgeClient::new(valid_config(), publisher);
        let result = client.open_change_request(&repository(), &draft())?;
        assert_eq!(result.id, "aspen-patch-1");
        assert_eq!(result.url, "aspen://aspen-repo-1/patches/aspen-patch-1");
        assert!(result.is_draft);
        let requests = client.publisher.requests()?;
        assert_eq!(requests.len(), 1);
        let request = requests.first().ok_or_else(|| Error::InvalidPolicy {
            field: "test.requests",
            reason: "missing recorded request".to_owned(),
        })?;
        assert_eq!(request.base_branch, "main");
        assert_eq!(request.head_branch, "changebot/update");
        assert_eq!(request.base_aspen_blake3, hex64('a'));
        assert_eq!(request.head_aspen_blake3, hex64('b'));
        Ok(())
    }

    #[test]
    fn command_publisher_creates_aspen_patch_from_json_protocol() -> Result<()> {
        let script = test_script(
            "aspen-publisher-success",
            r#"#!/usr/bin/env sh
cat >/dev/null
printf '%s\n' '{"patch_id":"patch-123","handle":"aspen://aspen-repo-1/patches/patch-123","diagnostic":"created Update dependency"}'
"#,
        )?;
        let publisher = CommandAspenPatchPublisher::new(CommandAspenPatchPublisherConfig::new(
            script.display().to_string(),
        ));
        let client = AspenForgeClient::new(valid_config(), publisher);
        let result = client.open_change_request(&repository(), &draft())?;
        assert_eq!(result.id, "patch-123");
        assert_eq!(result.url, "aspen://aspen-repo-1/patches/patch-123");
        assert!(result.is_draft);
        Ok(())
    }

    #[test]
    fn command_publisher_rejects_nonzero_exit_without_success_result() {
        let script = test_script(
            "aspen-publisher-fail",
            r#"#!/usr/bin/env sh
echo nope >&2
exit 7
"#,
        )
        .expect("script should be written");
        let publisher = CommandAspenPatchPublisher::new(CommandAspenPatchPublisherConfig::new(
            script.display().to_string(),
        ));
        let client = AspenForgeClient::new(valid_config(), publisher);
        let error = client.open_change_request(&repository(), &draft());
        assert!(matches!(
            error,
            Err(Error::InvalidPolicy {
                field: "aspen.command.exit_code",
                ..
            })
        ));
    }

    #[test]
    fn rejects_missing_base_mapping_before_publisher_mutation() {
        let mut config = valid_config();
        config.base_mapping.target_object_id.clear();
        let publisher = RecordingAspenPatchPublisher::default();
        let client = AspenForgeClient::new(config, publisher);
        let error = client.open_change_request(&repository(), &draft());
        assert!(matches!(
            error,
            Err(Error::InvalidPolicy {
                field: "provider_object_mapping.target_object_id",
                ..
            })
        ));
        let requests = client.publisher.requests();
        assert!(matches!(requests, Ok(requests) if requests.is_empty()));
    }

    #[test]
    fn rejects_mapping_for_wrong_git_sha1() {
        let mut config = valid_config();
        config.head_mapping.source_object_id = hex40('c');
        let publisher = RecordingAspenPatchPublisher::default();
        let client = AspenForgeClient::new(config, publisher);
        let error = client.open_change_request(&repository(), &draft());
        assert!(matches!(
            error,
            Err(Error::InvalidPolicy {
                field: "aspen.head_mapping.source_object_id",
                ..
            })
        ));
    }

    #[test]
    fn rejects_non_aspen_repository_without_mapping_or_http_fallback() {
        let publisher = RecordingAspenPatchPublisher::default();
        let client = AspenForgeClient::new(valid_config(), publisher);
        let mut repo = repository();
        repo.forge = ForgeKind::Forgejo;
        let error = client.open_change_request(&repo, &draft());
        assert!(matches!(
            error,
            Err(Error::InvalidPolicy {
                field: "aspen.repository.forge",
                ..
            })
        ));
    }

    fn repository() -> RepositoryRef {
        RepositoryRef {
            forge: ForgeKind::Aspen,
            owner: "aspen-owner".to_owned(),
            name: "aspen-repo".to_owned(),
            default_branch: BranchName {
                value: "main".to_owned(),
            },
        }
    }

    fn draft() -> ChangeRequestDraft {
        ChangeRequestDraft {
            title: "Update dependency".to_owned(),
            body: "Prepared by Changebot".to_owned(),
            branch_name: "changebot/update".to_owned(),
            mode: PublicationMode::DraftChangeRequest,
        }
    }

    fn valid_config() -> AspenAdapterConfig {
        AspenAdapterConfig {
            repository_id: "aspen-repo-1".to_owned(),
            provider_endpoint: "fixture://aspen".to_owned(),
            base_git_sha1: hex40('1'),
            head_git_sha1: hex40('2'),
            base_mapping: mapping(hex40('1'), hex64('a'), "fixture base bridge mapping"),
            head_mapping: mapping(hex40('2'), hex64('b'), "fixture head bridge mapping"),
            max_patch_handle_bytes: DEFAULT_MAX_PATCH_HANDLE_BYTES,
            max_diagnostic_bytes: DEFAULT_MAX_DIAGNOSTIC_BYTES,
        }
    }

    fn mapping(
        source_object_id: String,
        target_object_id: String,
        provenance: &str,
    ) -> ProviderObjectIdMappingEvidence {
        ProviderObjectIdMappingEvidence {
            repository_id: "aspen-repo-1".to_owned(),
            source_kind: ProviderNativeObjectKind::GitSha1,
            source_object_id,
            target_kind: ProviderNativeObjectKind::AspenBlake3,
            target_object_id,
            provenance: provenance.to_owned(),
        }
    }

    fn hex40(ch: char) -> String {
        std::iter::repeat_n(ch, 40).collect()
    }

    fn hex64(ch: char) -> String {
        std::iter::repeat_n(ch, 64).collect()
    }

    fn test_script(name: &str, content: &str) -> Result<std::path::PathBuf> {
        let path = std::env::temp_dir().join(format!(
            "changebot-{name}-{}-{}.py",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        ));
        let content = match content.strip_prefix("#!/usr/bin/env ") {
            Some(rest) => {
                let env_path = std::env::var_os("PATH")
                    .and_then(|path| {
                        std::env::split_paths(&path)
                            .map(|entry| entry.join("env"))
                            .find(|candidate| candidate.is_file())
                    })
                    .ok_or_else(|| Error::InvalidPolicy {
                        field: "test.script.env",
                        reason: "unable to resolve env from PATH for executable test fixture"
                            .to_owned(),
                    })?;
                format!("#!{} {}", env_path.display(), rest)
            }
            None => content.to_owned(),
        };
        std::fs::write(&path, content).map_err(|error| Error::InvalidPolicy {
            field: "test.script.write",
            reason: error.to_string(),
        })?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut permissions = std::fs::metadata(&path)
                .map_err(|error| Error::InvalidPolicy {
                    field: "test.script.metadata",
                    reason: error.to_string(),
                })?
                .permissions();
            permissions.set_mode(0o700);
            std::fs::set_permissions(&path, permissions).map_err(|error| Error::InvalidPolicy {
                field: "test.script.chmod",
                reason: error.to_string(),
            })?;
        }
        Ok(path)
    }
}
