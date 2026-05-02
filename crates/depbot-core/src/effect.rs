use alloc::string::String;
use alloc::vec::Vec;

use crate::domain::{CheckCommand, PublicationMode, UpdateCandidate};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HermesPurpose {
    AssessUpdateRisk,
    SynthesizeReleaseNotes,
    RepairFailingChecks,
    DraftChangeRequestDescription,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HermesRequest {
    pub purpose: HermesPurpose,
    pub prompt: String,
    pub context: String,
    pub response_schema: String,
    pub max_context_bytes: u32,
    pub max_attempts: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeRequestDraft {
    pub title: String,
    pub body: String,
    pub branch_name: String,
    pub mode: PublicationMode,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    WriteUpdateBranch {
        branch_name: String,
        updates: Vec<UpdateCandidate>,
    },
    RunChecks {
        branch_name: String,
        checks: Vec<CheckCommand>,
    },
    OpenChangeRequest {
        draft: ChangeRequestDraft,
    },
    ProducePatchSeries {
        branch_name: String,
        updates: Vec<UpdateCandidate>,
    },
    AskHermes {
        request: HermesRequest,
    },
    EscalateForHumanReview {
        reason: String,
        updates: Vec<UpdateCandidate>,
    },
}
