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
    PlainGit,
    Other,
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
