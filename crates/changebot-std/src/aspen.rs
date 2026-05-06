use std::sync::Mutex;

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
}
