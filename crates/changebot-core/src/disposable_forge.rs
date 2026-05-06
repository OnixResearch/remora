use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::{Error, ForgeKind, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisposableForgeLaneMode {
    DryRun,
    Execute,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisposableForgeLaneConfig {
    pub mode: DisposableForgeLaneMode,
    pub provider: ForgeKind,
    pub api_base_url: String,
    pub owner: String,
    pub repository: String,
    pub base_branch: String,
    pub head_branch: String,
    pub allowed_api_base_urls: Vec<String>,
    pub disposable_markers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisposableForgeLaneEvidence {
    pub clean_worktree: bool,
    pub pushed_ref: bool,
    pub bounded_checks: bool,
    pub publication_ready: bool,
    pub provider_mutation_allowed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisposableForgeLaneReadinessReport {
    pub status: DisposableForgeLaneStatus,
    pub mode: DisposableForgeLaneMode,
    pub provider: ForgeKind,
    pub api_base_url: String,
    pub repository: String,
    pub clean_worktree: bool,
    pub pushed_ref: bool,
    pub bounded_checks: bool,
    pub publication_ready: bool,
    pub provider_mutation_allowed: bool,
    pub block_reasons: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisposableForgeLaneStatus {
    Ready,
    Blocked,
}

impl DisposableForgeLaneConfig {
    pub fn validate(&self) -> Result<()> {
        validate_non_empty("disposable_forge.mode", mode_name(self.mode))?;
        match self.provider {
            ForgeKind::Forgejo | ForgeKind::Gitea | ForgeKind::GitHub => {}
            ForgeKind::PlainGit | ForgeKind::GitLab | ForgeKind::Aspen | ForgeKind::Other => {
                return Err(Error::InvalidPolicy {
                    field: "disposable_forge.provider",
                    reason: "disposable forge dogfood requires a change-request capable provider"
                        .to_string(),
                });
            }
        }
        validate_non_empty("disposable_forge.api_base_url", &self.api_base_url)?;
        validate_non_empty("disposable_forge.owner", &self.owner)?;
        validate_non_empty("disposable_forge.repository", &self.repository)?;
        validate_non_empty("disposable_forge.base_branch", &self.base_branch)?;
        validate_non_empty("disposable_forge.head_branch", &self.head_branch)?;
        if self.allowed_api_base_urls.is_empty() {
            return Err(Error::InvalidPolicy {
                field: "disposable_forge.allowed_api_base_urls",
                reason: "at least one allowlisted provider API base URL is required".to_string(),
            });
        }
        if self.disposable_markers.is_empty() {
            return Err(Error::InvalidPolicy {
                field: "disposable_forge.disposable_markers",
                reason: "at least one explicit disposable target marker is required".to_string(),
            });
        }
        for value in &self.allowed_api_base_urls {
            validate_non_empty("disposable_forge.allowed_api_base_urls[]", value)?;
        }
        for value in &self.disposable_markers {
            validate_non_empty("disposable_forge.disposable_markers[]", value)?;
        }
        Ok(())
    }
}

pub fn validate_disposable_forge_lane_readiness(
    config: &DisposableForgeLaneConfig,
    evidence: &DisposableForgeLaneEvidence,
) -> Result<DisposableForgeLaneReadinessReport> {
    config.validate()?;
    let mut block_reasons = Vec::new();

    if !config
        .allowed_api_base_urls
        .iter()
        .any(|value| value == &config.api_base_url)
    {
        block_reasons.push("provider-base-url-not-allowlisted".to_string());
    }
    if !target_has_disposable_marker(config) {
        block_reasons.push("missing-disposable-target-marker".to_string());
    }
    if !evidence.clean_worktree {
        block_reasons.push("clean-worktree-evidence-missing".to_string());
    }
    if !evidence.pushed_ref {
        block_reasons.push("pushed-ref-evidence-missing".to_string());
    }
    if !evidence.bounded_checks {
        block_reasons.push("bounded-check-evidence-missing".to_string());
    }
    if !evidence.publication_ready {
        block_reasons.push("publication-readiness-evidence-missing".to_string());
    }
    if matches!(config.mode, DisposableForgeLaneMode::Execute)
        && !evidence.provider_mutation_allowed
    {
        block_reasons.push("provider-mutation-not-explicitly-allowed".to_string());
    }

    Ok(DisposableForgeLaneReadinessReport {
        status: if block_reasons.is_empty() {
            DisposableForgeLaneStatus::Ready
        } else {
            DisposableForgeLaneStatus::Blocked
        },
        mode: config.mode,
        provider: config.provider,
        api_base_url: config.api_base_url.clone(),
        repository: format!("{}/{}", config.owner, config.repository),
        clean_worktree: evidence.clean_worktree,
        pushed_ref: evidence.pushed_ref,
        bounded_checks: evidence.bounded_checks,
        publication_ready: evidence.publication_ready,
        provider_mutation_allowed: evidence.provider_mutation_allowed,
        block_reasons,
    })
}

fn target_has_disposable_marker(config: &DisposableForgeLaneConfig) -> bool {
    config.disposable_markers.iter().any(|marker| {
        config.owner.contains(marker)
            || config.repository.contains(marker)
            || config.head_branch.contains(marker)
    })
}

fn validate_non_empty(field: &'static str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(Error::InvalidPolicy {
            field,
            reason: "value must not be empty".to_string(),
        });
    }
    Ok(())
}

fn mode_name(mode: DisposableForgeLaneMode) -> &'static str {
    match mode {
        DisposableForgeLaneMode::DryRun => "dry-run",
        DisposableForgeLaneMode::Execute => "execute",
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;
    use alloc::vec;

    use super::*;

    #[test]
    fn dry_run_readiness_does_not_require_mutation_permission() -> Result<()> {
        let report = validate_disposable_forge_lane_readiness(
            &config(DisposableForgeLaneMode::DryRun),
            &DisposableForgeLaneEvidence {
                clean_worktree: true,
                pushed_ref: true,
                bounded_checks: true,
                publication_ready: true,
                provider_mutation_allowed: false,
            },
        )?;

        assert_eq!(report.status, DisposableForgeLaneStatus::Ready);
        assert!(report.block_reasons.is_empty());
        Ok(())
    }

    #[test]
    fn execute_blocks_without_explicit_mutation_permission() -> Result<()> {
        let report = validate_disposable_forge_lane_readiness(
            &config(DisposableForgeLaneMode::Execute),
            &DisposableForgeLaneEvidence {
                clean_worktree: true,
                pushed_ref: true,
                bounded_checks: true,
                publication_ready: true,
                provider_mutation_allowed: false,
            },
        )?;

        assert_eq!(report.status, DisposableForgeLaneStatus::Blocked);
        assert!(
            report
                .block_reasons
                .contains(&String::from("provider-mutation-not-explicitly-allowed"))
        );
        Ok(())
    }

    #[test]
    fn execute_requires_disposable_marker_and_allowlisted_url() -> Result<()> {
        let mut bad = config(DisposableForgeLaneMode::Execute);
        bad.repository = "production".to_string();
        bad.owner = "acme".to_string();
        bad.head_branch = "changebot/update".to_string();
        bad.api_base_url = "https://forge.example.invalid/api/v1".to_string();

        let report = validate_disposable_forge_lane_readiness(
            &bad,
            &DisposableForgeLaneEvidence {
                clean_worktree: true,
                pushed_ref: true,
                bounded_checks: true,
                publication_ready: true,
                provider_mutation_allowed: true,
            },
        )?;

        assert_eq!(report.status, DisposableForgeLaneStatus::Blocked);
        assert!(
            report
                .block_reasons
                .contains(&String::from("provider-base-url-not-allowlisted"))
        );
        assert!(
            report
                .block_reasons
                .contains(&String::from("missing-disposable-target-marker"))
        );
        Ok(())
    }

    fn config(mode: DisposableForgeLaneMode) -> DisposableForgeLaneConfig {
        DisposableForgeLaneConfig {
            mode,
            provider: ForgeKind::Forgejo,
            api_base_url: "https://forgejo.invalid/api/v1".to_string(),
            owner: "changebot-dogfood".to_string(),
            repository: "changebot-disposable-fixture".to_string(),
            base_branch: "main".to_string(),
            head_branch: "changebot/disposable-dogfood".to_string(),
            allowed_api_base_urls: vec!["https://forgejo.invalid/api/v1".to_string()],
            disposable_markers: vec!["disposable".to_string(), "dogfood".to_string()],
        }
    }
}
