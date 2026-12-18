#![no_std]

extern crate alloc;

pub mod disposable_forge;
pub mod domain;
pub mod effect;
pub mod error;
pub mod external_analysis;
pub mod extraction;
pub mod hermes;
pub mod interaction;
pub mod operator;
pub mod planning;
pub mod radar_correlation;
pub mod review;
pub mod review_product;
pub mod tigerstyle_quality;

pub use disposable_forge::*;
pub use domain::*;
pub use effect::*;
pub use error::{Error, Result};
pub use external_analysis::*;
pub use extraction::*;
pub use hermes::*;
pub use interaction::*;
pub use operator::*;
pub use planning::*;
pub use radar_correlation::*;
pub use review::*;
pub use review_product::*;
pub use tigerstyle_quality::*;

pub const PROGRAM_NAME: &str = "remora";

pub fn startup_message() -> &'static str {
    "starting remora"
}

#[cfg(test)]
mod tests {
    use alloc::string::{String, ToString};
    use alloc::vec;
    use alloc::vec::Vec;

    use super::*;

    #[test]
    fn startup_message_names_program() {
        assert!(startup_message().contains(PROGRAM_NAME));
    }

    #[test]
    fn bound_violation_produces_no_plan() {
        let input = PlanningInput {
            repository: repository(),
            candidates: vec![
                candidate("serde", UpdateKind::Minor),
                candidate("snafu", UpdateKind::Patch),
            ],
            policy: policy(),
            bounds: RunBounds {
                max_candidates: 1,
                ..RunBounds::conservative_default()
            },
            forge_capabilities: ForgeCapabilities::full_review_forge(),
            observed_at_unix_ms: 1,
        };

        let result = plan_update_run(input);

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "candidates",
                actual: 2,
                max: 1,
            })
        ));
    }

    #[test]
    fn major_update_requests_hermes_as_validated_effect() {
        let input = PlanningInput {
            repository: repository(),
            candidates: vec![candidate("tokio", UpdateKind::Major)],
            policy: policy(),
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::full_review_forge(),
            observed_at_unix_ms: 1,
        };

        let plan = plan_update_run(input);
        assert!(plan.is_ok());
        let Ok(plan) = plan else {
            return;
        };

        let mut saw_hermes = false;
        let mut saw_branch = false;
        for effect in &plan.effects {
            match effect {
                Effect::AskHermes { request } => {
                    saw_hermes = true;
                    assert_eq!(request.purpose, HermesPurpose::AssessUpdateRisk);
                    assert!(request.max_context_bytes > 0);
                    assert!(request.max_attempts > 0);
                    assert!(request.response_schema.contains("requires_human"));
                }
                Effect::WriteUpdateBranch { .. } => {
                    saw_branch = true;
                }
                _ => {}
            }
        }

        assert!(saw_hermes);
        assert!(saw_branch);
        assert_eq!(plan.groups.len(), 1);
        assert!(plan.groups.iter().all(|group| group.requires_human_review));
    }

    #[test]
    fn draft_policy_rejects_plain_git_capability() {
        let policy = UpdatePolicy {
            publication_mode: PublicationMode::DraftChangeRequest,
            require_hermes_for_major: false,
            isolate_security_updates: true,
            required_checks: vec![CheckCommand {
                command: String::from("cargo test"),
            }],
        };

        let result = policy.validate_against_capabilities(ForgeCapabilities::plain_git());

        assert!(matches!(
            result,
            Err(Error::CapabilityMismatch {
                capability: "draft_change_requests",
            })
        ));
    }

    #[test]
    fn security_update_isolated_from_routine_batch() {
        let input = PlanningInput {
            repository: repository(),
            candidates: vec![
                candidate("ring", UpdateKind::Security),
                candidate("serde", UpdateKind::Minor),
                candidate("snafu", UpdateKind::Patch),
            ],
            policy: policy(),
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::full_review_forge(),
            observed_at_unix_ms: 1,
        };

        let plan = plan_update_run(input);
        assert!(plan.is_ok());
        let Ok(plan) = plan else {
            return;
        };

        assert_eq!(plan.groups.len(), 2);
        assert_eq!(
            plan.groups
                .iter()
                .filter(|group| group.updates.len() == 1)
                .count(),
            1
        );
        assert_eq!(
            plan.groups
                .iter()
                .filter(|group| group.updates.len() == 2)
                .count(),
            1
        );
    }

    #[test]
    fn effect_descriptions_round_trip_through_json() {
        let effect = Effect::AskHermes {
            request: HermesRequest {
                purpose: HermesPurpose::AssessUpdateRisk,
                prompt: String::from("Assess this update."),
                context: String::from("serde 1.0.0 -> 1.0.1"),
                response_schema: String::from("{\"risk\":\"low|medium|high\"}"),
                max_context_bytes: 4096,
                max_attempts: 1,
            },
        };

        let encoded = serde_json::to_string(&effect);
        assert!(encoded.is_ok());
        let Ok(encoded) = encoded else {
            return;
        };
        assert!(encoded.contains("AskHermes"));
        assert!(encoded.contains("AssessUpdateRisk"));
        assert!(encoded.contains("max_context_bytes"));

        let decoded = serde_json::from_str::<Effect>(&encoded);
        assert!(decoded.is_ok());
        let Ok(decoded) = decoded else {
            return;
        };
        assert_eq!(decoded, effect);
    }

    #[test]
    fn review_plan_posts_comment_and_requests_hermes_for_complex_diff() {
        let input = CodeReviewInput {
            repository: repository(),
            change_request: change_request(),
            diff: complex_diff(),
            deterministic_findings: vec![review_finding(90)],
            ci_failures: Vec::new(),
            policy: review_policy(),
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::full_review_forge(),
            observed_at_unix_ms: 1,
        };

        let plan = plan_code_review_run(input);
        assert!(plan.is_ok());
        let Ok(plan) = plan else {
            return;
        };

        assert_eq!(plan.workflow, WorkflowKind::CodeReview);
        assert_eq!(plan.findings.len(), 1);
        assert!(plan.effects.iter().any(|effect| matches!(
            effect,
            Effect::AskHermes {
                request: HermesRequest {
                    purpose: HermesPurpose::ReviewDiff,
                    ..
                }
            }
        )));
        assert!(
            plan.effects
                .iter()
                .any(|effect| matches!(effect, Effect::PostReviewComment { .. }))
        );
        let comment = plan.effects.iter().find_map(|effect| match effect {
            Effect::PostReviewComment { comment } => Some(comment),
            _ => None,
        });
        assert!(comment.is_some());
        if let Some(comment) = comment {
            let anchor = comment.inline_anchor.as_ref();
            assert!(anchor.is_some());
            if let Some(anchor) = anchor {
                assert_eq!(anchor.start_line, Some(10));
                assert_eq!(anchor.start_side, Some(ReviewInlineSide::Right));
                assert_eq!(anchor.line, 12);
            }
        }
    }

    #[test]
    fn missing_inline_anchor_uses_summary_fallback_without_comment() {
        let mut diff = simple_diff();
        for file in &mut diff.files {
            file.inline_anchors.clear();
        }
        let input = CodeReviewInput {
            repository: repository(),
            change_request: change_request(),
            diff,
            deterministic_findings: vec![review_finding(90)],
            ci_failures: Vec::new(),
            policy: review_policy(),
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::full_review_forge(),
            observed_at_unix_ms: 1,
        };

        let plan = plan_code_review_run(input);
        assert!(plan.is_ok());
        let Ok(plan) = plan else {
            return;
        };

        assert!(
            !plan
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::PostReviewComment { .. }))
        );
        assert!(
            plan.effects
                .iter()
                .any(|effect| matches!(effect, Effect::SubmitReview { .. }))
        );
        assert!(plan.effects.iter().any(|effect| matches!(
            effect,
            Effect::EscalateReview { reason, findings }
                if reason == "requested inline review comment could not be anchored"
                    && findings.len() == 1
        )));
    }

    #[test]
    fn oversized_review_diff_fails_closed() {
        let input = CodeReviewInput {
            repository: repository(),
            change_request: change_request(),
            diff: DiffObservation {
                total_bytes: 65,
                ..complex_diff()
            },
            deterministic_findings: vec![review_finding(90)],
            ci_failures: Vec::new(),
            policy: review_policy(),
            bounds: RunBounds {
                max_generated_diff_bytes: 64,
                ..RunBounds::conservative_default()
            },
            forge_capabilities: ForgeCapabilities::full_review_forge(),
            observed_at_unix_ms: 1,
        };

        let result = plan_code_review_run(input);

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "review_bytes",
                actual: 65,
                max: 64,
            })
        ));
    }

    #[test]
    fn unsupported_inline_comments_require_summary_fallback() {
        let mut capabilities = ForgeCapabilities::plain_git();
        capabilities.review_submission = true;
        let policy = ReviewPolicy {
            allow_summary_fallback: false,
            ..review_policy()
        };

        let result = policy.validate_against_capabilities(capabilities);

        assert!(matches!(
            result,
            Err(Error::CapabilityMismatch {
                capability: "inline_review_comments",
            })
        ));
    }

    #[test]
    fn low_confidence_review_finding_escalates_without_comment() {
        let input = CodeReviewInput {
            repository: repository(),
            change_request: change_request(),
            diff: simple_diff(),
            deterministic_findings: vec![review_finding(40)],
            ci_failures: Vec::new(),
            policy: review_policy(),
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::full_review_forge(),
            observed_at_unix_ms: 1,
        };

        let plan = plan_code_review_run(input);
        assert!(plan.is_ok());
        let Ok(plan) = plan else {
            return;
        };

        assert!(
            plan.effects
                .iter()
                .any(|effect| matches!(effect, Effect::EscalateReview { .. }))
        );
        assert!(
            !plan
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::PostReviewComment { .. }))
        );
    }

    #[test]
    fn malformed_hermes_review_response_is_rejected() {
        let response = HermesReviewResponse {
            findings: vec![ReviewFinding {
                source: ReviewFindingSource::Deterministic,
                ..hermes_review_finding()
            }],
            summary: Some(String::from("summary")),
            suggested_patches: vec![],
        };

        let result = validate_hermes_review_response(&response, RunBounds::conservative_default());

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "hermes_response.finding.source",
                ..
            })
        ));
    }

    #[test]
    fn hermes_review_response_rejects_oversized_patch() {
        let response = HermesReviewResponse {
            findings: vec![hermes_review_finding()],
            summary: Some(String::from("summary")),
            suggested_patches: vec![ReviewPatchDraft {
                change_request_id: String::from("cr-1"),
                file_path: String::from("src/lib.rs"),
                patch: String::from("abcdef"),
            }],
        };

        let result = validate_hermes_review_response(
            &response,
            RunBounds {
                max_generated_diff_bytes: 5,
                ..RunBounds::conservative_default()
            },
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "hermes_response.patch_bytes",
                actual: 6,
                max: 5,
            })
        ));
    }

    #[test]
    fn review_plan_requests_hermes_for_provider_check_failures() {
        let input = CodeReviewInput {
            repository: repository(),
            change_request: change_request(),
            diff: simple_diff(),
            deterministic_findings: Vec::new(),
            ci_failures: vec![check_failure(0)],
            policy: review_policy(),
            bounds: RunBounds::conservative_default(),
            forge_capabilities: ForgeCapabilities::full_review_forge(),
            observed_at_unix_ms: 1,
        };

        let plan = plan_code_review_run(input);
        assert!(plan.is_ok());
        let Ok(plan) = plan else {
            return;
        };

        assert!(plan.effects.iter().any(|effect| matches!(
            effect,
            Effect::AskHermes {
                request: HermesRequest {
                    purpose: HermesPurpose::ExplainCheckFailure,
                    ..
                }
            }
        )));
    }

    #[test]
    fn ci_failure_triage_requests_hermes_before_repair_limit() {
        let input = CiFailureTriageInput {
            repository: repository(),
            change_request: change_request(),
            failures: vec![check_failure(0)],
            policy: review_policy(),
            bounds: RunBounds::conservative_default(),
            observed_at_unix_ms: 1,
        };

        let plan = plan_ci_failure_triage_run(input);
        assert!(plan.is_ok());
        let Ok(plan) = plan else {
            return;
        };

        assert_eq!(plan.workflow, WorkflowKind::CiFailureTriage);
        assert!(plan.effects.iter().any(|effect| matches!(
            effect,
            Effect::AskHermes {
                request: HermesRequest {
                    purpose: HermesPurpose::ExplainCheckFailure,
                    ..
                }
            }
        )));
    }

    #[test]
    fn ci_failure_triage_escalates_after_repair_limit() {
        let input = CiFailureTriageInput {
            repository: repository(),
            change_request: change_request(),
            failures: vec![check_failure(1)],
            policy: review_policy(),
            bounds: RunBounds::conservative_default(),
            observed_at_unix_ms: 1,
        };

        let plan = plan_ci_failure_triage_run(input);
        assert!(plan.is_ok());
        let Ok(plan) = plan else {
            return;
        };

        assert!(
            plan.effects
                .iter()
                .any(|effect| matches!(effect, Effect::EscalateReview { .. }))
        );
        assert!(!plan.effects.iter().any(|effect| matches!(
            effect,
            Effect::AskHermes {
                request: HermesRequest {
                    purpose: HermesPurpose::ExplainCheckFailure,
                    ..
                }
            }
        )));
    }

    #[test]
    fn ci_failure_triage_rejects_oversized_logs() {
        let input = CiFailureTriageInput {
            repository: repository(),
            change_request: change_request(),
            failures: vec![CheckFailureObservation {
                log_bytes: 9,
                ..check_failure(0)
            }],
            policy: review_policy(),
            bounds: RunBounds {
                max_ci_log_context_bytes: 8,
                ..RunBounds::conservative_default()
            },
            observed_at_unix_ms: 1,
        };

        let result = plan_ci_failure_triage_run(input);

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "ci_log_context_bytes",
                actual: 9,
                max: 8,
            })
        ));
    }

    fn repository() -> RepositoryRef {
        RepositoryRef {
            forge: ForgeKind::Forgejo,
            owner: String::from("example"),
            name: String::from("service"),
            default_branch: BranchName {
                value: String::from("main"),
            },
        }
    }

    fn policy() -> UpdatePolicy {
        UpdatePolicy {
            publication_mode: PublicationMode::DraftChangeRequest,
            require_hermes_for_major: true,
            isolate_security_updates: true,
            required_checks: vec![CheckCommand {
                command: String::from("cargo test --workspace"),
            }],
        }
    }

    fn candidate(name: &str, update_kind: UpdateKind) -> UpdateCandidate {
        UpdateCandidate {
            dependency: DependencyName {
                value: String::from(name),
            },
            ecosystem: Ecosystem::Cargo,
            manifest_path: String::from("Cargo.toml"),
            current_version: VersionText {
                value: String::from("1.0.0"),
            },
            target_version: VersionText {
                value: String::from("2.0.0"),
            },
            update_kind,
            risk: RiskLevel::Medium,
        }
    }

    fn change_request() -> ChangeRequestRef {
        ChangeRequestRef {
            id: String::from("cr-1"),
            title: String::from("Update serde"),
            source_branch: String::from("remora/update-1"),
            target_branch: String::from("main"),
        }
    }

    fn review_policy() -> ReviewPolicy {
        ReviewPolicy {
            publish_inline_comments: true,
            allow_summary_fallback: true,
            request_hermes_for_complex_diff: true,
            min_comment_confidence: 80,
            max_repair_attempts: 1,
        }
    }

    fn simple_diff() -> DiffObservation {
        DiffObservation {
            files: vec![DiffFileObservation {
                path: String::from("src/lib.rs"),
                hunks: 1,
                added_lines: 4,
                deleted_lines: 1,
                bytes: 128,
                inline_anchors: vec![ReviewInlineAnchor {
                    commit_id: String::from("abc123"),
                    file_path: String::from("src/lib.rs"),
                    line: 12,
                    side: ReviewInlineSide::Right,
                    start_line: None,
                    start_side: None,
                }],
            }],
            total_hunks: 1,
            total_added_lines: 4,
            total_deleted_lines: 1,
            total_bytes: 128,
        }
    }

    fn complex_diff() -> DiffObservation {
        DiffObservation {
            files: vec![
                DiffFileObservation {
                    path: String::from("src/lib.rs"),
                    hunks: 1,
                    added_lines: 4,
                    deleted_lines: 1,
                    bytes: 128,
                    inline_anchors: vec![
                        ReviewInlineAnchor {
                            commit_id: String::from("abc123"),
                            file_path: String::from("src/lib.rs"),
                            line: 10,
                            side: ReviewInlineSide::Right,
                            start_line: None,
                            start_side: None,
                        },
                        ReviewInlineAnchor {
                            commit_id: String::from("abc123"),
                            file_path: String::from("src/lib.rs"),
                            line: 12,
                            side: ReviewInlineSide::Right,
                            start_line: None,
                            start_side: None,
                        },
                    ],
                },
                DiffFileObservation {
                    path: String::from("src/main.rs"),
                    hunks: 1,
                    added_lines: 3,
                    deleted_lines: 0,
                    bytes: 96,
                    inline_anchors: Vec::new(),
                },
            ],
            total_hunks: 2,
            total_added_lines: 7,
            total_deleted_lines: 1,
            total_bytes: 224,
        }
    }

    fn review_finding(confidence: u8) -> ReviewFinding {
        ReviewFinding {
            source: ReviewFindingSource::Deterministic,
            severity: ReviewSeverity::Warning,
            category: String::from("test-gap"),
            message: String::from("Add a regression test for the changed branch."),
            file_path: Some(String::from("src/lib.rs")),
            line_range: Some(LineRange { start: 10, end: 12 }),
            confidence,
            suggested_remediation: Some(String::from("Add a focused unit test.")),
        }
    }

    fn hermes_review_finding() -> ReviewFinding {
        ReviewFinding {
            source: ReviewFindingSource::HermesAssisted,
            severity: ReviewSeverity::Suggestion,
            category: String::from("maintainability"),
            message: String::from("Consider extracting a helper."),
            file_path: Some(String::from("src/lib.rs")),
            line_range: Some(LineRange { start: 4, end: 6 }),
            confidence: 90,
            suggested_remediation: Some(String::from("Extract a named helper function.")),
        }
    }

    #[test]
    fn review_severity_accepts_lowercase_reasoning_output() -> Result<()> {
        let finding: ReviewFinding = serde_json::from_str(
            r#"{
                "severity":"blocking",
                "message":"example"
            }"#,
        )
        .map_err(|error| Error::InvalidPolicy {
            field: "review_finding_json",
            reason: error.to_string(),
        })?;
        assert_eq!(finding.severity, ReviewSeverity::Blocking);
        assert_eq!(finding.source, ReviewFindingSource::HermesAssisted);
        assert_eq!(finding.category, "reasoning");
        assert_eq!(finding.confidence, 100);
        let review: HermesReviewResponse =
            serde_json::from_str(r#"{"findings":[{"severity":"blocking","message":"example"}]}"#)
                .map_err(|error| Error::InvalidPolicy {
                field: "review_response_json",
                reason: error.to_string(),
            })?;
        assert_eq!(review.suggested_patches.len(), 0);
        Ok(())
    }

    fn check_failure(repair_attempts: u32) -> CheckFailureObservation {
        CheckFailureObservation {
            check_name: String::from("cargo test"),
            exit_code: 101,
            log_excerpt: String::from("test failed"),
            log_bytes: 11,
            repair_attempts,
        }
    }
}
