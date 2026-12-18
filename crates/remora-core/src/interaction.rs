use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::domain::RepositoryRef;
use crate::effect::{HermesPurpose, HermesRequest};
use crate::error::{Error, Result};
use crate::planning::RunBounds;
use crate::review::ChangeRequestRef;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewInteractionSource {
    ProviderComment,
    Cli,
    ScheduledOperator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewInteractionCommand {
    AskQuestion,
    Pause,
    Resume,
    Resolve,
    Rereview,
    Summarize,
}

impl ReviewInteractionCommand {
    const fn requires_authorized_actor(self) -> bool {
        match self {
            Self::AskQuestion | Self::Summarize => false,
            Self::Pause | Self::Resume | Self::Resolve | Self::Rereview => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewAutomationState {
    Active,
    Paused,
    Resolved,
    RereviewRequested,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewInteractionActor {
    pub actor_id: String,
    #[serde(default)]
    pub display_name: String,
    pub authorized: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewInteractionEvent {
    pub event_id: String,
    pub source: ReviewInteractionSource,
    pub actor: ReviewInteractionActor,
    pub command: ReviewInteractionCommand,
    pub body: String,
    #[serde(default)]
    pub referenced_finding_ids: Vec<String>,
    pub observed_at_unix_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewInteractionPolicy {
    pub bot_identity: String,
    pub allow_reasoning_replies: bool,
    pub max_event_body_bytes: u32,
    pub max_history_events: u32,
    pub max_referenced_findings: u32,
}

impl ReviewInteractionPolicy {
    pub const fn conservative_default() -> Self {
        Self {
            bot_identity: String::new(),
            allow_reasoning_replies: false,
            max_event_body_bytes: 4 * 1024,
            max_history_events: 8,
            max_referenced_findings: 8,
        }
    }

    pub fn validate(&self) -> Result<()> {
        validate_non_empty("interaction.bot_identity", &self.bot_identity)?;
        validate_positive(
            "interaction.max_event_body_bytes",
            self.max_event_body_bytes,
        )?;
        validate_positive("interaction.max_history_events", self.max_history_events)?;
        validate_positive(
            "interaction.max_referenced_findings",
            self.max_referenced_findings,
        )?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewInteractionInput {
    pub repository: RepositoryRef,
    pub change_request: ChangeRequestRef,
    pub event: ReviewInteractionEvent,
    #[serde(default)]
    pub history: Vec<ReviewInteractionEvent>,
    pub current_state: ReviewAutomationState,
    pub policy: ReviewInteractionPolicy,
    pub bounds: RunBounds,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewInteractionPlan {
    pub repository: RepositoryRef,
    pub change_request: ChangeRequestRef,
    pub event_id: String,
    pub state: ReviewAutomationState,
    pub effects: Vec<ReviewInteractionEffect>,
    pub diagnostics: Vec<ReviewInteractionDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewInteractionEffect {
    AskReasoning {
        request: HermesRequest,
    },
    PostReviewReply {
        reply: ReviewReplyDraft,
    },
    UpdateReviewState {
        state: ReviewAutomationState,
        reason: String,
    },
    EscalateInteraction {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewReplyDraft {
    pub change_request_id: String,
    pub in_reply_to_event_id: String,
    pub body: String,
    #[serde(default)]
    pub cited_source_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewInteractionDiagnostic {
    pub code: String,
    pub message: String,
}

pub fn plan_review_interaction(input: ReviewInteractionInput) -> Result<ReviewInteractionPlan> {
    input.bounds.validate()?;
    input.policy.validate()?;
    validate_event(&input.event, &input.policy)?;
    validate_count(
        "interaction.history",
        input.history.len(),
        input.policy.max_history_events,
    )?;
    for event in &input.history {
        validate_event(event, &input.policy)?;
    }

    if input.event.command.requires_authorized_actor() && !input.event.actor.authorized {
        return Err(Error::InvalidPolicy {
            field: "interaction.actor.authorized",
            reason: "review-control commands require an authorized actor".into(),
        });
    }

    let mut state = input.current_state;
    let mut effects = Vec::new();
    let mut diagnostics = Vec::new();

    match input.event.command {
        ReviewInteractionCommand::AskQuestion => {
            if input.policy.allow_reasoning_replies {
                effects.push(ReviewInteractionEffect::AskReasoning {
                    request: interaction_reasoning_request(
                        &input.change_request,
                        &input.event,
                        &input.history,
                        input.bounds,
                    ),
                });
            } else {
                effects.push(ReviewInteractionEffect::EscalateInteraction {
                    reason: "reasoning replies are disabled by policy".into(),
                });
            }
        }
        ReviewInteractionCommand::Summarize => {
            effects.push(ReviewInteractionEffect::PostReviewReply {
                reply: ReviewReplyDraft {
                    change_request_id: input.change_request.id.clone(),
                    in_reply_to_event_id: input.event.event_id.clone(),
                    body: "Remora recorded the summarize request; summary generation is deferred to the review orchestration workflow.".into(),
                    cited_source_ids: input.event.referenced_finding_ids.clone(),
                },
            });
        }
        ReviewInteractionCommand::Pause => {
            state = ReviewAutomationState::Paused;
            effects.push(ReviewInteractionEffect::UpdateReviewState {
                state,
                reason: "authorized pause command".into(),
            });
        }
        ReviewInteractionCommand::Resume => {
            state = ReviewAutomationState::Active;
            effects.push(ReviewInteractionEffect::UpdateReviewState {
                state,
                reason: "authorized resume command".into(),
            });
        }
        ReviewInteractionCommand::Resolve => {
            state = ReviewAutomationState::Resolved;
            effects.push(ReviewInteractionEffect::UpdateReviewState {
                state,
                reason: "authorized resolve command".into(),
            });
        }
        ReviewInteractionCommand::Rereview => {
            state = ReviewAutomationState::RereviewRequested;
            effects.push(ReviewInteractionEffect::UpdateReviewState {
                state,
                reason: "authorized rereview command".into(),
            });
        }
    }

    if input.history.len() == input.policy.max_history_events as usize {
        diagnostics.push(ReviewInteractionDiagnostic {
            code: "history_at_bound".into(),
            message: "interaction history reached the configured bound".into(),
        });
    }

    Ok(ReviewInteractionPlan {
        repository: input.repository,
        change_request: input.change_request,
        event_id: input.event.event_id,
        state,
        effects,
        diagnostics,
    })
}

fn validate_event(event: &ReviewInteractionEvent, policy: &ReviewInteractionPolicy) -> Result<()> {
    validate_non_empty("interaction.event_id", &event.event_id)?;
    validate_non_empty("interaction.actor.actor_id", &event.actor.actor_id)?;
    validate_non_empty("interaction.body", &event.body)?;
    validate_byte_len("interaction.body", &event.body, policy.max_event_body_bytes)?;
    validate_count(
        "interaction.referenced_finding_ids",
        event.referenced_finding_ids.len(),
        policy.max_referenced_findings,
    )?;
    for finding_id in &event.referenced_finding_ids {
        validate_non_empty("interaction.referenced_finding_id", finding_id)?;
    }
    Ok(())
}

fn interaction_reasoning_request(
    change_request: &ChangeRequestRef,
    event: &ReviewInteractionEvent,
    history: &[ReviewInteractionEvent],
    bounds: RunBounds,
) -> HermesRequest {
    HermesRequest {
        purpose: HermesPurpose::ReviewDiff,
        prompt: "Draft a concise, cited reply to the review interaction event.".into(),
        context: interaction_context(change_request, event, history, bounds),
        response_schema:
            "{\"reply_body\":\"string\",\"cited_source_ids\":[\"string\"],\"confidence\":0}".into(),
        max_context_bytes: bounds.max_release_note_context_bytes,
        max_attempts: bounds.max_retry_attempts,
    }
}

fn interaction_context(
    change_request: &ChangeRequestRef,
    event: &ReviewInteractionEvent,
    history: &[ReviewInteractionEvent],
    bounds: RunBounds,
) -> String {
    let mut context = String::new();
    push_bounded(
        &mut context,
        "change_request_id=",
        bounds.max_release_note_context_bytes,
    );
    push_bounded(
        &mut context,
        &change_request.id,
        bounds.max_release_note_context_bytes,
    );
    push_bounded(
        &mut context,
        "\ncommand=",
        bounds.max_release_note_context_bytes,
    );
    push_bounded(
        &mut context,
        command_name(event.command),
        bounds.max_release_note_context_bytes,
    );
    push_bounded(
        &mut context,
        "\nbody=",
        bounds.max_release_note_context_bytes,
    );
    push_bounded(
        &mut context,
        &event.body,
        bounds.max_release_note_context_bytes,
    );
    for prior in history {
        push_bounded(
            &mut context,
            "\nhistory_event=",
            bounds.max_release_note_context_bytes,
        );
        push_bounded(
            &mut context,
            &prior.event_id,
            bounds.max_release_note_context_bytes,
        );
        push_bounded(&mut context, ":", bounds.max_release_note_context_bytes);
        push_bounded(
            &mut context,
            &prior.body,
            bounds.max_release_note_context_bytes,
        );
    }
    context
}

fn command_name(command: ReviewInteractionCommand) -> &'static str {
    match command {
        ReviewInteractionCommand::AskQuestion => "ask_question",
        ReviewInteractionCommand::Pause => "pause",
        ReviewInteractionCommand::Resume => "resume",
        ReviewInteractionCommand::Resolve => "resolve",
        ReviewInteractionCommand::Rereview => "rereview",
        ReviewInteractionCommand::Summarize => "summarize",
    }
}

fn push_bounded(target: &mut String, value: &str, max_bytes: u32) {
    let remaining = (max_bytes as usize).saturating_sub(target.len());
    if remaining == 0 {
        return;
    }
    if value.len() <= remaining {
        target.push_str(value);
        return;
    }
    let mut end = 0usize;
    for (idx, _) in value.char_indices() {
        if idx > remaining {
            break;
        }
        end = idx;
    }
    if end > 0 {
        target.push_str(&value[..end]);
    }
}

fn validate_positive(field: &'static str, value: u32) -> Result<()> {
    if value == 0 {
        return Err(Error::InvalidBound { field });
    }
    Ok(())
}

fn validate_non_empty(field: &'static str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(Error::InvalidPolicy {
            field,
            reason: "value must not be empty".into(),
        });
    }
    Ok(())
}

fn validate_byte_len(field: &'static str, value: &str, max: u32) -> Result<()> {
    if value.len() > max as usize {
        return Err(Error::BoundExceeded {
            field,
            actual: bounded_u32(value.len()),
            max,
        });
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

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use crate::domain::{BranchName, ForgeKind};

    use super::*;

    #[test]
    fn question_plans_bounded_reasoning_reply() {
        let input = input_for(ReviewInteractionCommand::AskQuestion, false, true);

        let plan = plan_review_interaction(input);
        assert!(plan.is_ok());
        let Ok(plan) = plan else {
            return;
        };

        assert_eq!(plan.state, ReviewAutomationState::Active);
        assert_eq!(plan.effects.len(), 1);
        let Some(effect) = plan.effects.first() else {
            return;
        };
        assert!(matches!(
            effect,
            ReviewInteractionEffect::AskReasoning { .. }
        ));
        let ReviewInteractionEffect::AskReasoning { request } = effect else {
            return;
        };
        assert_eq!(request.purpose, HermesPurpose::ReviewDiff);
        assert!(request.context.contains("change_request_id=7"));
        assert!(request.response_schema.contains("reply_body"));
    }

    #[test]
    fn unauthorized_pause_fails_closed() {
        let input = input_for(ReviewInteractionCommand::Pause, false, false);

        let result = plan_review_interaction(input);

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "interaction.actor.authorized",
                ..
            })
        ));
    }

    #[test]
    fn authorized_pause_updates_state_without_reasoning() {
        let input = input_for(ReviewInteractionCommand::Pause, true, true);

        let plan = plan_review_interaction(input);
        assert!(plan.is_ok());
        let Ok(plan) = plan else {
            return;
        };

        assert_eq!(plan.state, ReviewAutomationState::Paused);
        let Some(effect) = plan.effects.first() else {
            return;
        };
        assert!(matches!(
            effect,
            ReviewInteractionEffect::UpdateReviewState {
                state: ReviewAutomationState::Paused,
                ..
            }
        ));
    }

    #[test]
    fn oversized_body_fails_closed() {
        let mut input = input_for(ReviewInteractionCommand::AskQuestion, false, true);
        input.policy.max_event_body_bytes = 4;

        let result = plan_review_interaction(input);

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "interaction.body",
                ..
            })
        ));
    }

    #[test]
    fn over_limit_history_fails_closed() {
        let mut input = input_for(ReviewInteractionCommand::AskQuestion, false, true);
        input.policy.max_history_events = 1;
        input
            .history
            .push(event("old-1", ReviewInteractionCommand::AskQuestion, true));
        input
            .history
            .push(event("old-2", ReviewInteractionCommand::AskQuestion, true));

        let result = plan_review_interaction(input);

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "interaction.history",
                ..
            })
        ));
    }

    fn input_for(
        command: ReviewInteractionCommand,
        authorized: bool,
        allow_reasoning: bool,
    ) -> ReviewInteractionInput {
        ReviewInteractionInput {
            repository: repository(),
            change_request: ChangeRequestRef {
                id: "7".into(),
                title: "review me".into(),
                source_branch: "feature".into(),
                target_branch: "main".into(),
            },
            event: ReviewInteractionEvent {
                actor: ReviewInteractionActor {
                    actor_id: "alice".into(),
                    display_name: String::new(),
                    authorized,
                },
                ..event("event-1", command, authorized)
            },
            history: Vec::new(),
            current_state: ReviewAutomationState::Active,
            policy: ReviewInteractionPolicy {
                bot_identity: "remora".into(),
                allow_reasoning_replies: allow_reasoning,
                max_event_body_bytes: 256,
                max_history_events: 4,
                max_referenced_findings: 4,
            },
            bounds: RunBounds::conservative_default(),
        }
    }

    fn event(
        event_id: &str,
        command: ReviewInteractionCommand,
        authorized: bool,
    ) -> ReviewInteractionEvent {
        ReviewInteractionEvent {
            event_id: event_id.into(),
            source: ReviewInteractionSource::ProviderComment,
            actor: ReviewInteractionActor {
                actor_id: "alice".into(),
                display_name: String::new(),
                authorized,
            },
            command,
            body: "why did you suggest this?".into(),
            referenced_finding_ids: alloc::vec!["finding-1".into()],
            observed_at_unix_ms: 1,
        }
    }

    fn repository() -> RepositoryRef {
        RepositoryRef {
            forge: ForgeKind::GitHub,
            owner: "owner".into(),
            name: "repo".into(),
            default_branch: BranchName {
                value: "main".into(),
            },
        }
    }
}
