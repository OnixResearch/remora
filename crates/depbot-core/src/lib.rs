#![no_std]

extern crate alloc;

pub mod domain;
pub mod effect;
pub mod error;
pub mod planning;

pub use domain::*;
pub use effect::*;
pub use error::{Error, Result};
pub use planning::*;

pub const PROGRAM_NAME: &str = "depbot";

pub fn startup_message() -> &'static str {
    "starting depbot"
}

#[cfg(test)]
mod tests {
    use alloc::string::String;
    use alloc::vec;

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
}
