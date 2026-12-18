extern crate alloc;

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::{ChangeRequestRef, ReviewFinding, ReviewSeverity};

pub const REVIEW_PRODUCT_SCHEMA_V1: &str = "remora.review-product.v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewProductBounds {
    pub max_items: u32,
    pub max_text_bytes: u32,
    pub max_path_bytes: u32,
}

impl ReviewProductBounds {
    pub const fn conservative_default() -> Self {
        Self {
            max_items: 64,
            max_text_bytes: 1024,
            max_path_bytes: 256,
        }
    }

    pub fn validate(self) -> Result<()> {
        validate_positive("review_product.max_items", self.max_items)?;
        validate_positive("review_product.max_text_bytes", self.max_text_bytes)?;
        validate_positive("review_product.max_path_bytes", self.max_path_bytes)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnowledgeBasePolicyArtifact {
    pub schema_version: String,
    pub sources: Vec<KnowledgeSource>,
    pub rules: Vec<KnowledgeRule>,
    pub bounded_learning: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnowledgeSource {
    pub id: String,
    pub path: String,
    pub digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnowledgeRule {
    pub id: String,
    pub summary: String,
    pub evidence_source_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewWalkthroughArtifact {
    pub schema_version: String,
    pub change_request: ChangeRequestRef,
    pub summary: String,
    pub sections: Vec<WalkthroughSection>,
    pub finding_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WalkthroughSection {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewerLifecycleState {
    Requested,
    WaitingForChanges,
    Approved,
    Blocked,
    Dismissed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerLifecycleReport {
    pub schema_version: String,
    pub change_request: ChangeRequestRef,
    pub reviewers: Vec<ReviewerLifecycleEntry>,
    pub required_reviewers_satisfied: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerLifecycleEntry {
    pub reviewer: String,
    pub state: ReviewerLifecycleState,
    pub evidence: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FinishingTouchKind {
    Test,
    Documentation,
    Simplification,
    ConflictResolution,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinishingTouchProposalArtifact {
    pub schema_version: String,
    pub change_request: ChangeRequestRef,
    pub proposals: Vec<FinishingTouchProposal>,
    pub apply_requires_operator_confirmation: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinishingTouchProposal {
    pub id: String,
    pub kind: FinishingTouchKind,
    pub rationale: String,
    pub patch_path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnalyzerSignalKind {
    Security,
    Quality,
    Dependency,
    Test,
    Style,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyzerCatalogArtifact {
    pub schema_version: String,
    pub analyzers: Vec<AnalyzerDescriptor>,
    pub normalized_findings: Vec<AnalyzerFinding>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyzerDescriptor {
    pub id: String,
    pub signal_kind: AnalyzerSignalKind,
    pub command_profile: String,
    pub read_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyzerFinding {
    pub analyzer_id: String,
    pub severity: ReviewSeverity,
    pub summary: String,
    pub evidence: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IssueWorkflowActionKind {
    Create,
    Enrich,
    Plan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IssueWorkflowReport {
    pub schema_version: String,
    pub change_request: ChangeRequestRef,
    pub actions: Vec<IssueWorkflowAction>,
    pub dry_run: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IssueWorkflowAction {
    pub kind: IssueWorkflowActionKind,
    pub title: String,
    pub body: String,
    pub labels: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProductSurfaceKind {
    Cli,
    ServiceWebhook,
    Chat,
    Ide,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductSurfaceDescriptor {
    pub schema_version: String,
    pub surface: ProductSurfaceKind,
    pub entrypoint: String,
    pub core_artifacts: Vec<String>,
    pub forge_neutral: bool,
}

impl KnowledgeBasePolicyArtifact {
    pub fn validate(&self, bounds: ReviewProductBounds) -> Result<()> {
        bounds.validate()?;
        validate_schema(&self.schema_version)?;
        validate_count("knowledge.sources", self.sources.len(), bounds.max_items)?;
        validate_count("knowledge.rules", self.rules.len(), bounds.max_items)?;
        if !self.bounded_learning {
            return invalid_policy(
                "knowledge.bounded_learning",
                "knowledge learning must be explicitly bounded",
            );
        }
        for source in &self.sources {
            validate_text("knowledge.source.id", &source.id, bounds.max_text_bytes)?;
            validate_text("knowledge.source.path", &source.path, bounds.max_path_bytes)?;
            validate_text(
                "knowledge.source.digest",
                &source.digest,
                bounds.max_text_bytes,
            )?;
        }
        for rule in &self.rules {
            validate_text("knowledge.rule.id", &rule.id, bounds.max_text_bytes)?;
            validate_text(
                "knowledge.rule.summary",
                &rule.summary,
                bounds.max_text_bytes,
            )?;
            validate_count(
                "knowledge.rule.evidence_source_ids",
                rule.evidence_source_ids.len(),
                bounds.max_items,
            )?;
        }
        Ok(())
    }
}

impl ReviewWalkthroughArtifact {
    pub fn from_findings(
        change_request: ChangeRequestRef,
        findings: &[ReviewFinding],
        bounds: ReviewProductBounds,
    ) -> Result<Self> {
        bounds.validate()?;
        validate_count("walkthrough.findings", findings.len(), bounds.max_items)?;
        let summary = if findings.is_empty() {
            "No review findings were produced.".to_owned()
        } else {
            format!(
                "{} review finding(s) summarized for operator review.",
                findings.len()
            )
        };
        let finding_ids = findings
            .iter()
            .enumerate()
            .map(|(index, _)| format!("finding-{index}"))
            .collect();
        let sections = vec![WalkthroughSection {
            title: "Review summary".to_owned(),
            body: summary.clone(),
        }];
        let artifact = Self {
            schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
            change_request,
            summary,
            sections,
            finding_ids,
        };
        artifact.validate(bounds)?;
        Ok(artifact)
    }

    pub fn validate(&self, bounds: ReviewProductBounds) -> Result<()> {
        bounds.validate()?;
        validate_schema(&self.schema_version)?;
        validate_change_request(&self.change_request, bounds)?;
        validate_text("walkthrough.summary", &self.summary, bounds.max_text_bytes)?;
        validate_count(
            "walkthrough.sections",
            self.sections.len(),
            bounds.max_items,
        )?;
        validate_count(
            "walkthrough.finding_ids",
            self.finding_ids.len(),
            bounds.max_items,
        )?;
        for section in &self.sections {
            validate_text(
                "walkthrough.section.title",
                &section.title,
                bounds.max_text_bytes,
            )?;
            validate_text(
                "walkthrough.section.body",
                &section.body,
                bounds.max_text_bytes,
            )?;
        }
        Ok(())
    }
}

macro_rules! impl_validate_report {
    ($ty:ty, $field:ident, $label:literal) => {
        impl $ty {
            pub fn validate(&self, bounds: ReviewProductBounds) -> Result<()> {
                bounds.validate()?;
                validate_schema(&self.schema_version)?;
                validate_change_request(&self.change_request, bounds)?;
                validate_count($label, self.$field.len(), bounds.max_items)?;
                Ok(())
            }
        }
    };
}

impl_validate_report!(
    ReviewerLifecycleReport,
    reviewers,
    "reviewer_lifecycle.reviewers"
);
impl_validate_report!(
    FinishingTouchProposalArtifact,
    proposals,
    "finishing_touch.proposals"
);
impl_validate_report!(IssueWorkflowReport, actions, "issue_workflow.actions");

impl AnalyzerCatalogArtifact {
    pub fn validate(&self, bounds: ReviewProductBounds) -> Result<()> {
        bounds.validate()?;
        validate_schema(&self.schema_version)?;
        validate_count(
            "analyzer_catalog.analyzers",
            self.analyzers.len(),
            bounds.max_items,
        )?;
        validate_count(
            "analyzer_catalog.normalized_findings",
            self.normalized_findings.len(),
            bounds.max_items,
        )?;
        for analyzer in &self.analyzers {
            validate_text("analyzer.id", &analyzer.id, bounds.max_text_bytes)?;
            validate_text(
                "analyzer.command_profile",
                &analyzer.command_profile,
                bounds.max_text_bytes,
            )?;
            if !analyzer.read_only {
                return invalid_policy(
                    "analyzer.read_only",
                    "analyzer catalog entries must be read-only by default",
                );
            }
        }
        Ok(())
    }
}

impl ProductSurfaceDescriptor {
    pub fn validate(&self, bounds: ReviewProductBounds) -> Result<()> {
        bounds.validate()?;
        validate_schema(&self.schema_version)?;
        validate_text(
            "product_surface.entrypoint",
            &self.entrypoint,
            bounds.max_text_bytes,
        )?;
        validate_count(
            "product_surface.core_artifacts",
            self.core_artifacts.len(),
            bounds.max_items,
        )?;
        if !self.forge_neutral {
            return invalid_policy(
                "product_surface.forge_neutral",
                "product surfaces must stay forge-neutral",
            );
        }
        Ok(())
    }
}

fn validate_schema(schema: &str) -> Result<()> {
    if schema == REVIEW_PRODUCT_SCHEMA_V1 {
        Ok(())
    } else {
        invalid_policy("schema_version", "unsupported review product schema")
    }
}

fn validate_positive(field: &'static str, value: u32) -> Result<()> {
    if value == 0 {
        Err(Error::InvalidBound { field })
    } else {
        Ok(())
    }
}

fn validate_count(field: &'static str, len: usize, max: u32) -> Result<()> {
    if len > max as usize {
        Err(Error::BoundExceeded {
            field,
            actual: len as u32,
            max,
        })
    } else {
        Ok(())
    }
}

fn validate_text(field: &'static str, value: &str, max: u32) -> Result<()> {
    if value.is_empty() {
        return invalid_policy(field, "must not be empty");
    }
    if value.len() > max as usize {
        return Err(Error::BoundExceeded {
            field,
            actual: value.len() as u32,
            max,
        });
    }
    Ok(())
}

fn validate_change_request(
    change_request: &ChangeRequestRef,
    bounds: ReviewProductBounds,
) -> Result<()> {
    validate_text(
        "change_request.id",
        &change_request.id,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "change_request.title",
        &change_request.title,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "change_request.source_branch",
        &change_request.source_branch,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "change_request.target_branch",
        &change_request.target_branch,
        bounds.max_text_bytes,
    )
}

fn invalid_policy<T>(field: &'static str, reason: &'static str) -> Result<T> {
    Err(Error::InvalidPolicy {
        field,
        reason: reason.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cr() -> ChangeRequestRef {
        ChangeRequestRef {
            id: "7".to_owned(),
            title: "Update deps".to_owned(),
            source_branch: "remora/update".to_owned(),
            target_branch: "main".to_owned(),
        }
    }

    #[test]
    fn knowledge_policy_requires_bounded_learning() {
        let artifact = KnowledgeBasePolicyArtifact {
            schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
            sources: vec![KnowledgeSource {
                id: "style".to_owned(),
                path: "docs/style.md".to_owned(),
                digest: "sha256:abc".to_owned(),
            }],
            rules: vec![KnowledgeRule {
                id: "prefer-tests".to_owned(),
                summary: "Prefer regression tests for fixes.".to_owned(),
                evidence_source_ids: vec!["style".to_owned()],
            }],
            bounded_learning: true,
        };
        assert!(
            artifact
                .validate(ReviewProductBounds::conservative_default())
                .is_ok()
        );
        let mut unbounded = artifact.clone();
        unbounded.bounded_learning = false;
        assert!(
            unbounded
                .validate(ReviewProductBounds::conservative_default())
                .is_err()
        );
    }

    #[test]
    fn walkthrough_is_bounded() -> Result<()> {
        let artifact = ReviewWalkthroughArtifact::from_findings(
            cr(),
            &[],
            ReviewProductBounds::conservative_default(),
        )?;
        assert_eq!(artifact.finding_ids.len(), 0);
        assert!(
            artifact
                .validate(ReviewProductBounds::conservative_default())
                .is_ok()
        );
        Ok(())
    }

    #[test]
    fn analyzer_catalog_fails_closed_on_mutating_tool() {
        let artifact = AnalyzerCatalogArtifact {
            schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
            analyzers: vec![AnalyzerDescriptor {
                id: "semgrep".to_owned(),
                signal_kind: AnalyzerSignalKind::Security,
                command_profile: "semgrep --json".to_owned(),
                read_only: false,
            }],
            normalized_findings: Vec::new(),
        };
        assert!(
            artifact
                .validate(ReviewProductBounds::conservative_default())
                .is_err()
        );
    }

    #[test]
    fn product_surface_must_be_forge_neutral() {
        let descriptor = ProductSurfaceDescriptor {
            schema_version: REVIEW_PRODUCT_SCHEMA_V1.to_owned(),
            surface: ProductSurfaceKind::Cli,
            entrypoint: "remora review product-sample".to_owned(),
            core_artifacts: vec!["walkthrough".to_owned()],
            forge_neutral: false,
        };
        assert!(
            descriptor
                .validate(ReviewProductBounds::conservative_default())
                .is_err()
        );
    }
}
