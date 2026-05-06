extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ForgeKind {
    GitHub,
    GitLab,
    Forgejo,
    Gitea,
    Aspen,
    PlainGit,
    Other,
}

impl ForgeKind {
    pub const fn provider_family(self) -> ForgeProviderFamily {
        match self {
            Self::GitHub | Self::GitLab | Self::Forgejo | Self::Gitea => {
                ForgeProviderFamily::HttpApi
            }
            Self::Aspen => ForgeProviderFamily::AspenForge,
            Self::PlainGit => ForgeProviderFamily::GitOnly,
            Self::Other => ForgeProviderFamily::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ForgeProviderFamily {
    HttpApi,
    AspenForge,
    GitOnly,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GitTransportKind {
    Local,
    Ssh,
    Https,
    AspenRemoteHelper,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderNativeObjectKind {
    GitSha1,
    AspenBlake3,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderObjectIdMappingEvidence {
    pub repository_id: String,
    pub source_kind: ProviderNativeObjectKind,
    pub source_object_id: String,
    pub target_kind: ProviderNativeObjectKind,
    pub target_object_id: String,
    pub provenance: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForgeProviderDescriptor {
    pub provider_family: ForgeProviderFamily,
    pub transport: GitTransportKind,
    pub forge_kind: ForgeKind,
    pub capabilities: ForgeCapabilities,
    pub requires_object_id_mapping: bool,
}

pub use crate::review::WorkflowKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BranchName {
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepositoryRef {
    pub forge: ForgeKind,
    pub owner: String,
    pub name: String,
    pub default_branch: BranchName,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForgeCapabilities {
    pub draft_change_requests: bool,
    pub labels: bool,
    pub reviewers: bool,
    pub status_checks: bool,
    pub comments: bool,
    pub inline_review_comments: bool,
    pub review_submission: bool,
    pub auto_merge: bool,
    pub patch_series: bool,
}

impl ForgeCapabilities {
    pub const fn plain_git() -> Self {
        Self {
            draft_change_requests: false,
            labels: false,
            reviewers: false,
            status_checks: false,
            comments: false,
            inline_review_comments: false,
            review_submission: false,
            auto_merge: false,
            patch_series: true,
        }
    }

    pub const fn full_review_forge() -> Self {
        Self {
            draft_change_requests: true,
            labels: true,
            reviewers: true,
            status_checks: true,
            comments: true,
            inline_review_comments: true,
            review_submission: true,
            auto_merge: true,
            patch_series: false,
        }
    }

    pub const fn aspen_patch_forge() -> Self {
        Self {
            draft_change_requests: true,
            labels: false,
            reviewers: false,
            status_checks: false,
            comments: true,
            inline_review_comments: false,
            review_submission: false,
            auto_merge: false,
            patch_series: false,
        }
    }
}

impl ProviderObjectIdMappingEvidence {
    pub fn validate_git_sha1_to_aspen_blake3(&self, repository_id: &str) -> Result<()> {
        validate_required_text("provider_object_mapping.repository_id", &self.repository_id)?;
        validate_required_text(
            "provider_object_mapping.source_object_id",
            &self.source_object_id,
        )?;
        validate_required_text(
            "provider_object_mapping.target_object_id",
            &self.target_object_id,
        )?;
        validate_required_text("provider_object_mapping.provenance", &self.provenance)?;
        if self.repository_id != repository_id {
            return Err(Error::InvalidPolicy {
                field: "provider_object_mapping.repository_id",
                reason: "mapping repository id must match publication repository".into(),
            });
        }
        if self.source_kind != ProviderNativeObjectKind::GitSha1 {
            return Err(Error::InvalidPolicy {
                field: "provider_object_mapping.source_kind",
                reason: "Aspen publication requires Git SHA-1 source object evidence".into(),
            });
        }
        if self.target_kind != ProviderNativeObjectKind::AspenBlake3 {
            return Err(Error::InvalidPolicy {
                field: "provider_object_mapping.target_kind",
                reason: "Aspen publication requires Aspen BLAKE3 target object evidence".into(),
            });
        }
        validate_hex_len(
            "provider_object_mapping.source_object_id",
            &self.source_object_id,
            40,
        )?;
        validate_hex_len(
            "provider_object_mapping.target_object_id",
            &self.target_object_id,
            64,
        )?;
        Ok(())
    }
}

impl ForgeProviderDescriptor {
    pub fn http_api(forge_kind: ForgeKind, transport: GitTransportKind) -> Result<Self> {
        match forge_kind.provider_family() {
            ForgeProviderFamily::HttpApi => Ok(Self {
                provider_family: ForgeProviderFamily::HttpApi,
                transport,
                forge_kind,
                capabilities: ForgeCapabilities::full_review_forge(),
                requires_object_id_mapping: false,
            }),
            _ => Err(Error::InvalidPolicy {
                field: "forge_provider.forge_kind",
                reason: "HTTP API provider family requires GitHub, GitLab, Forgejo, or Gitea"
                    .into(),
            }),
        }
    }

    pub const fn aspen(transport: GitTransportKind) -> Self {
        Self {
            provider_family: ForgeProviderFamily::AspenForge,
            transport,
            forge_kind: ForgeKind::Aspen,
            capabilities: ForgeCapabilities::aspen_patch_forge(),
            requires_object_id_mapping: true,
        }
    }

    pub const fn git_only(transport: GitTransportKind) -> Self {
        Self {
            provider_family: ForgeProviderFamily::GitOnly,
            transport,
            forge_kind: ForgeKind::PlainGit,
            capabilities: ForgeCapabilities::plain_git(),
            requires_object_id_mapping: false,
        }
    }

    pub fn validate_capability_matrix(&self) -> Result<()> {
        if self.forge_kind.provider_family() != self.provider_family {
            return Err(Error::InvalidPolicy {
                field: "forge_provider.provider_family",
                reason: "provider family must match forge kind".into(),
            });
        }
        match self.provider_family {
            ForgeProviderFamily::HttpApi => {
                if self.requires_object_id_mapping {
                    return Err(Error::InvalidPolicy {
                        field: "forge_provider.requires_object_id_mapping",
                        reason: "HTTP API providers must not require Aspen object mapping".into(),
                    });
                }
                if !self.capabilities.draft_change_requests {
                    return Err(Error::CapabilityMismatch {
                        capability: "draft_change_requests",
                    });
                }
            }
            ForgeProviderFamily::AspenForge => {
                if !self.requires_object_id_mapping {
                    return Err(Error::InvalidPolicy {
                        field: "forge_provider.requires_object_id_mapping",
                        reason: "Aspen providers require explicit object id mapping evidence"
                            .into(),
                    });
                }
                if !self.capabilities.draft_change_requests {
                    return Err(Error::CapabilityMismatch {
                        capability: "draft_change_requests",
                    });
                }
            }
            ForgeProviderFamily::GitOnly => {
                if self.capabilities.draft_change_requests {
                    return Err(Error::InvalidPolicy {
                        field: "forge_provider.capabilities.draft_change_requests",
                        reason: "Git-only providers must not advertise change request publication"
                            .into(),
                    });
                }
                if !self.capabilities.patch_series {
                    return Err(Error::CapabilityMismatch {
                        capability: "patch_series",
                    });
                }
            }
            ForgeProviderFamily::Unknown => {
                return Err(Error::InvalidPolicy {
                    field: "forge_provider.provider_family",
                    reason: "unknown provider family is not publishable".into(),
                });
            }
        }
        Ok(())
    }
}

fn validate_required_text(field: &'static str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(Error::InvalidPolicy {
            field,
            reason: "value must not be empty".into(),
        });
    }
    Ok(())
}

fn validate_hex_len(field: &'static str, value: &str, expected_len: usize) -> Result<()> {
    if value.len() != expected_len || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(Error::InvalidPolicy {
            field,
            reason: "object id must be lowercase or uppercase hex with the expected length".into(),
        });
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PublicationMode {
    DraftChangeRequest,
    ReadyChangeRequest,
    PatchSeries,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ecosystem {
    Cargo,
    Nix,
    Npm,
    Python,
    Go,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DependencyName {
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionText {
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestObservation {
    pub ecosystem: Ecosystem,
    pub manifest_path: String,
    pub lockfile_path: Option<String>,
    pub dependencies: Vec<DependencyDeclaration>,
    pub diagnostics: Vec<ManifestDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DependencyDeclaration {
    pub name: DependencyName,
    pub current_version: VersionText,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestDiagnostic {
    pub manifest_path: String,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateKind {
    Patch,
    Minor,
    Major,
    Security,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateCandidate {
    pub dependency: DependencyName,
    pub ecosystem: Ecosystem,
    pub manifest_path: String,
    pub current_version: VersionText,
    pub target_version: VersionText,
    pub update_kind: UpdateKind,
    pub risk: RiskLevel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckCommand {
    pub command: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePolicy {
    pub publication_mode: PublicationMode,
    pub require_hermes_for_major: bool,
    pub isolate_security_updates: bool,
    pub required_checks: Vec<CheckCommand>,
}

impl UpdatePolicy {
    pub fn validate_against_capabilities(&self, capabilities: ForgeCapabilities) -> Result<()> {
        match self.publication_mode {
            PublicationMode::DraftChangeRequest => {
                if !capabilities.draft_change_requests {
                    return Err(Error::CapabilityMismatch {
                        capability: "draft_change_requests",
                    });
                }
            }
            PublicationMode::PatchSeries => {
                if !capabilities.patch_series {
                    return Err(Error::CapabilityMismatch {
                        capability: "patch_series",
                    });
                }
            }
            PublicationMode::ReadyChangeRequest => {}
        }

        Ok(())
    }
}

#[cfg(test)]
mod provider_family_tests {
    use alloc::string::String;

    use super::*;

    #[test]
    fn http_aspen_and_git_only_capability_matrices_validate() -> Result<()> {
        let http = ForgeProviderDescriptor::http_api(ForgeKind::Forgejo, GitTransportKind::Https)?;
        let aspen = ForgeProviderDescriptor::aspen(GitTransportKind::AspenRemoteHelper);
        let git_only = ForgeProviderDescriptor::git_only(GitTransportKind::Local);

        http.validate_capability_matrix()?;
        aspen.validate_capability_matrix()?;
        git_only.validate_capability_matrix()?;

        assert_eq!(http.provider_family, ForgeProviderFamily::HttpApi);
        assert_eq!(aspen.provider_family, ForgeProviderFamily::AspenForge);
        assert_eq!(git_only.provider_family, ForgeProviderFamily::GitOnly);
        assert!(!http.requires_object_id_mapping);
        assert!(aspen.requires_object_id_mapping);
        assert!(!git_only.capabilities.draft_change_requests);
        assert!(git_only.capabilities.patch_series);
        Ok(())
    }

    #[test]
    fn aspen_mapping_requires_git_sha1_to_blake3_for_same_repository() -> Result<()> {
        let mapping = ProviderObjectIdMappingEvidence {
            repository_id: String::from("aspen-repo-1"),
            source_kind: ProviderNativeObjectKind::GitSha1,
            source_object_id: String::from("0123456789abcdef0123456789abcdef01234567"),
            target_kind: ProviderNativeObjectKind::AspenBlake3,
            target_object_id: String::from(
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            ),
            provenance: String::from("git-remote-aspen bridge mapping fixture"),
        };

        mapping.validate_git_sha1_to_aspen_blake3("aspen-repo-1")?;

        let wrong_repository = mapping.validate_git_sha1_to_aspen_blake3("other-repo");
        assert!(matches!(
            wrong_repository,
            Err(Error::InvalidPolicy {
                field: "provider_object_mapping.repository_id",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn http_providers_do_not_accept_aspen_mapping_requirement() -> Result<()> {
        let mut http = ForgeProviderDescriptor::http_api(ForgeKind::GitHub, GitTransportKind::Ssh)?;
        http.requires_object_id_mapping = true;

        let result = http.validate_capability_matrix();

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "forge_provider.requires_object_id_mapping",
                ..
            })
        ));
        Ok(())
    }

    #[test]
    fn aspen_provider_rejects_missing_mapping_requirement() {
        let mut aspen = ForgeProviderDescriptor::aspen(GitTransportKind::AspenRemoteHelper);
        aspen.requires_object_id_mapping = false;

        let result = aspen.validate_capability_matrix();

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "forge_provider.requires_object_id_mapping",
                ..
            })
        ));
    }
}
