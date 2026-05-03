use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::domain::{
    ForgeCapabilities, PublicationMode, RepositoryRef, RiskLevel, UpdateCandidate, UpdateKind,
    UpdatePolicy,
};
use crate::effect::{ChangeRequestDraft, Effect, HermesPurpose, HermesRequest};
use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunBounds {
    pub max_repositories: u32,
    pub max_manifests: u32,
    pub max_candidates: u32,
    pub max_update_batch_size: u32,
    pub max_retry_attempts: u32,
    pub max_repair_attempts: u32,
    pub max_release_note_context_bytes: u32,
    pub max_generated_diff_bytes: u32,
    pub max_review_files: u32,
    pub max_review_hunks: u32,
    pub max_review_lines: u32,
    pub max_review_comments: u32,
    pub max_ci_log_context_bytes: u32,
    pub max_queued_change_requests: u32,
}

impl RunBounds {
    pub const fn conservative_default() -> Self {
        Self {
            max_repositories: 16,
            max_manifests: 64,
            max_candidates: 128,
            max_update_batch_size: 4,
            max_retry_attempts: 2,
            max_repair_attempts: 1,
            max_release_note_context_bytes: 64 * 1024,
            max_generated_diff_bytes: 512 * 1024,
            max_review_files: 64,
            max_review_hunks: 256,
            max_review_lines: 4_096,
            max_review_comments: 32,
            max_ci_log_context_bytes: 64 * 1024,
            max_queued_change_requests: 16,
        }
    }

    pub fn validate(self) -> Result<()> {
        validate_positive("max_repositories", self.max_repositories)?;
        validate_positive("max_manifests", self.max_manifests)?;
        validate_positive("max_candidates", self.max_candidates)?;
        validate_positive("max_update_batch_size", self.max_update_batch_size)?;
        validate_positive("max_retry_attempts", self.max_retry_attempts)?;
        validate_positive("max_repair_attempts", self.max_repair_attempts)?;
        validate_positive(
            "max_release_note_context_bytes",
            self.max_release_note_context_bytes,
        )?;
        validate_positive("max_generated_diff_bytes", self.max_generated_diff_bytes)?;
        validate_positive("max_review_files", self.max_review_files)?;
        validate_positive("max_review_hunks", self.max_review_hunks)?;
        validate_positive("max_review_lines", self.max_review_lines)?;
        validate_positive("max_review_comments", self.max_review_comments)?;
        validate_positive("max_ci_log_context_bytes", self.max_ci_log_context_bytes)?;
        validate_positive(
            "max_queued_change_requests",
            self.max_queued_change_requests,
        )?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanningInput {
    pub repository: RepositoryRef,
    pub candidates: Vec<UpdateCandidate>,
    pub policy: UpdatePolicy,
    pub bounds: RunBounds,
    pub forge_capabilities: ForgeCapabilities,
    pub observed_at_unix_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateGroup {
    pub branch_name: String,
    pub updates: Vec<UpdateCandidate>,
    pub risk: RiskLevel,
    pub requires_human_review: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePlan {
    pub repository: RepositoryRef,
    pub groups: Vec<UpdateGroup>,
    pub effects: Vec<Effect>,
}

pub fn plan_update_run(input: PlanningInput) -> Result<UpdatePlan> {
    input.bounds.validate()?;
    input
        .policy
        .validate_against_capabilities(input.forge_capabilities)?;
    validate_count(
        "candidates",
        input.candidates.len(),
        input.bounds.max_candidates,
    )?;

    let mut groups = Vec::new();
    let mut effects = Vec::new();
    let mut queued_change_requests = 0u32;
    let mut current_batch = Vec::new();

    for candidate in input.candidates {
        if must_isolate(&candidate, &input.policy) {
            flush_batch(
                &mut current_batch,
                &mut groups,
                &mut effects,
                &input.policy,
                input.bounds,
                &mut queued_change_requests,
            )?;
            push_group(
                alloc::vec![candidate],
                &mut groups,
                &mut effects,
                &input.policy,
                input.bounds,
                &mut queued_change_requests,
            )?;
        } else {
            current_batch.push(candidate);
            validate_count(
                "batch_updates",
                current_batch.len(),
                input.bounds.max_update_batch_size,
            )?;
            if current_batch.len() == input.bounds.max_update_batch_size as usize {
                flush_batch(
                    &mut current_batch,
                    &mut groups,
                    &mut effects,
                    &input.policy,
                    input.bounds,
                    &mut queued_change_requests,
                )?;
            }
        }
    }

    flush_batch(
        &mut current_batch,
        &mut groups,
        &mut effects,
        &input.policy,
        input.bounds,
        &mut queued_change_requests,
    )?;

    Ok(UpdatePlan {
        repository: input.repository,
        groups,
        effects,
    })
}

fn validate_positive(field: &'static str, value: u32) -> Result<()> {
    if value == 0 {
        return Err(Error::InvalidBound { field });
    }
    Ok(())
}

fn validate_count(field: &'static str, actual_len: usize, max: u32) -> Result<()> {
    if actual_len > max as usize {
        return Err(Error::BoundExceeded {
            field,
            actual: bounded_u32(actual_len),
            max,
        });
    }
    Ok(())
}

fn bounded_u32(value: usize) -> u32 {
    if value > u32::MAX as usize {
        return u32::MAX;
    }
    value as u32
}

fn must_isolate(candidate: &UpdateCandidate, policy: &UpdatePolicy) -> bool {
    policy.isolate_security_updates && candidate.update_kind == UpdateKind::Security
}

fn flush_batch(
    current_batch: &mut Vec<UpdateCandidate>,
    groups: &mut Vec<UpdateGroup>,
    effects: &mut Vec<Effect>,
    policy: &UpdatePolicy,
    bounds: RunBounds,
    queued_change_requests: &mut u32,
) -> Result<()> {
    if current_batch.is_empty() {
        return Ok(());
    }

    let updates = core::mem::take(current_batch);
    push_group(
        updates,
        groups,
        effects,
        policy,
        bounds,
        queued_change_requests,
    )
}

fn push_group(
    updates: Vec<UpdateCandidate>,
    groups: &mut Vec<UpdateGroup>,
    effects: &mut Vec<Effect>,
    policy: &UpdatePolicy,
    bounds: RunBounds,
    queued_change_requests: &mut u32,
) -> Result<()> {
    validate_count("group_updates", updates.len(), bounds.max_update_batch_size)?;
    *queued_change_requests = queued_change_requests.saturating_add(1);
    if *queued_change_requests > bounds.max_queued_change_requests {
        return Err(Error::BoundExceeded {
            field: "queued_change_requests",
            actual: *queued_change_requests,
            max: bounds.max_queued_change_requests,
        });
    }

    let risk = group_risk(&updates);
    let requires_human_review = requires_review(&updates, policy);
    let branch_name = branch_name_for_group(*queued_change_requests);

    if requires_human_review {
        effects.push(Effect::AskHermes {
            request: risk_assessment_request(&updates, bounds),
        });
    }

    effects.push(Effect::WriteUpdateBranch {
        branch_name: branch_name.clone(),
        updates: updates.clone(),
    });

    if policy.required_checks.is_empty() {
        effects.push(Effect::EscalateForHumanReview {
            reason: String::from("no required checks configured"),
            updates: updates.clone(),
        });
    } else {
        effects.push(Effect::RunChecks {
            branch_name: branch_name.clone(),
            checks: policy.required_checks.clone(),
        });
    }

    match policy.publication_mode {
        PublicationMode::PatchSeries => {
            effects.push(Effect::ProducePatchSeries {
                branch_name: branch_name.clone(),
                updates: updates.clone(),
            });
        }
        PublicationMode::DraftChangeRequest | PublicationMode::ReadyChangeRequest => {
            effects.push(Effect::OpenChangeRequest {
                draft: ChangeRequestDraft {
                    title: change_request_title(&updates),
                    body: String::from(
                        "Generated by changebot. Shell must fill verified evidence.",
                    ),
                    branch_name: branch_name.clone(),
                    mode: policy.publication_mode,
                },
            });
        }
    }

    groups.push(UpdateGroup {
        branch_name,
        updates,
        risk,
        requires_human_review,
    });

    Ok(())
}

fn group_risk(updates: &[UpdateCandidate]) -> RiskLevel {
    let mut risk = RiskLevel::Low;
    for update in updates {
        risk = max_risk(risk, update.risk);
        if update.update_kind == UpdateKind::Major {
            risk = max_risk(risk, RiskLevel::High);
        }
    }
    risk
}

fn max_risk(left: RiskLevel, right: RiskLevel) -> RiskLevel {
    if risk_rank(right) > risk_rank(left) {
        return right;
    }
    left
}

fn risk_rank(risk: RiskLevel) -> u8 {
    match risk {
        RiskLevel::Low => 1,
        RiskLevel::Medium => 2,
        RiskLevel::High => 3,
        RiskLevel::Unknown => 4,
    }
}

fn requires_review(updates: &[UpdateCandidate], policy: &UpdatePolicy) -> bool {
    if !policy.require_hermes_for_major {
        return false;
    }

    for update in updates {
        if update.update_kind == UpdateKind::Major {
            return true;
        }
    }
    false
}

fn risk_assessment_request(updates: &[UpdateCandidate], bounds: RunBounds) -> HermesRequest {
    HermesRequest {
        purpose: HermesPurpose::AssessUpdateRisk,
        prompt: String::from("Assess dependency update risk and return the required schema."),
        context: update_context(updates),
        response_schema: String::from(
            "{\"risk\":\"low|medium|high\",\"summary\":\"string\",\"requires_human\":true}",
        ),
        max_context_bytes: bounds.max_release_note_context_bytes,
        max_attempts: bounds.max_repair_attempts,
    }
}

fn update_context(updates: &[UpdateCandidate]) -> String {
    let mut context = String::from("updates:");
    for update in updates {
        context.push(' ');
        context.push_str(&update.dependency.value);
        context.push(' ');
        context.push_str(&update.current_version.value);
        context.push_str(" -> ");
        context.push_str(&update.target_version.value);
        context.push(';');
    }
    context
}

fn branch_name_for_group(group_number: u32) -> String {
    format!("changebot/update-{group_number}")
}

fn change_request_title(updates: &[UpdateCandidate]) -> String {
    let mut title = String::from("Update dependencies");
    for update in updates {
        title.push_str(": ");
        title.push_str(&update.dependency.value);
    }
    title
}
