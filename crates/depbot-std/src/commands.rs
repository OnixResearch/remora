use std::path::{Path, PathBuf};

use depbot_core::{Ecosystem, Effect, Error, Result, UpdateCandidate};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutableEffectPlan {
    pub effect_index: u32,
    pub effect_kind: String,
    pub commands: Vec<ExecutableCommand>,
    pub deferred_reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutableCommand {
    pub program: String,
    pub args: Vec<String>,
    pub working_directory: String,
    pub description: String,
    pub mutates_workspace: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutablePlanLimits {
    pub max_effects: u32,
    pub max_updates_per_effect: u32,
    pub max_checks_per_effect: u32,
}

impl ExecutablePlanLimits {
    pub const fn conservative_default() -> Self {
        Self {
            max_effects: 64,
            max_updates_per_effect: 16,
            max_checks_per_effect: 16,
        }
    }

    fn validate(self) -> Result<()> {
        validate_positive("max_effects", self.max_effects)?;
        validate_positive("max_updates_per_effect", self.max_updates_per_effect)?;
        validate_positive("max_checks_per_effect", self.max_checks_per_effect)?;
        Ok(())
    }
}

pub fn plan_executable_effects(
    root: &Path,
    effects: &[Effect],
    limits: ExecutablePlanLimits,
) -> Result<Vec<ExecutableEffectPlan>> {
    limits.validate()?;
    validate_existing_root(root)?;
    validate_count("effect_count", effects.len(), limits.max_effects)?;

    let mut plans = Vec::with_capacity(effects.len());
    for (index, effect) in effects.iter().enumerate() {
        plans.push(plan_executable_effect(root, index, effect, limits)?);
    }
    Ok(plans)
}

fn plan_executable_effect(
    root: &Path,
    index: usize,
    effect: &Effect,
    limits: ExecutablePlanLimits,
) -> Result<ExecutableEffectPlan> {
    let effect_index = bounded_u32("effect_index", index)?;
    match effect {
        Effect::WriteUpdateBranch {
            branch_name,
            updates,
        } => plan_update_branch(root, effect_index, branch_name, updates, limits),
        Effect::RunChecks {
            branch_name,
            checks,
        } => {
            validate_non_empty("branch_name", branch_name)?;
            validate_count("check_count", checks.len(), limits.max_checks_per_effect)?;
            let mut commands = Vec::with_capacity(checks.len());
            for check in checks {
                validate_non_empty("check.command", &check.command)?;
                commands.push(shell_command(
                    root,
                    &check.command,
                    format!("run checks on `{branch_name}`"),
                    false,
                ));
            }
            Ok(ExecutableEffectPlan {
                effect_index,
                effect_kind: "RunChecks".to_owned(),
                commands,
                deferred_reason: None,
            })
        }
        Effect::ProducePatchSeries {
            branch_name,
            updates,
        } => {
            validate_non_empty("branch_name", branch_name)?;
            validate_count("update_count", updates.len(), limits.max_updates_per_effect)?;
            let patch_path = patch_path_for_branch(root, branch_name)?;
            let command = ExecutableCommand {
                program: "git".to_owned(),
                args: vec![
                    "diff".to_owned(),
                    "--binary".to_owned(),
                    "--output".to_owned(),
                    patch_path.to_string_lossy().into_owned(),
                ],
                working_directory: root.to_string_lossy().into_owned(),
                description: format!("write patch series for `{branch_name}`"),
                mutates_workspace: false,
            };
            Ok(ExecutableEffectPlan {
                effect_index,
                effect_kind: "ProducePatchSeries".to_owned(),
                commands: vec![command],
                deferred_reason: None,
            })
        }
        Effect::OpenChangeRequest { .. } => deferred(
            effect_index,
            "OpenChangeRequest",
            "requires a concrete forge client",
        ),
        Effect::AskHermes { .. } => deferred(effect_index, "AskHermes", "requires a Hermes client"),
        Effect::EscalateForHumanReview { .. } => deferred(
            effect_index,
            "EscalateForHumanReview",
            "requires an escalation sink",
        ),
        Effect::PostReviewComment { .. } => deferred(
            effect_index,
            "PostReviewComment",
            "requires a concrete forge client",
        ),
        Effect::SubmitReview { .. } => deferred(
            effect_index,
            "SubmitReview",
            "requires a concrete forge client",
        ),
        Effect::ProduceReviewPatch { .. } => deferred(
            effect_index,
            "ProduceReviewPatch",
            "requires a concrete forge client",
        ),
        Effect::EscalateReview { .. } => deferred(
            effect_index,
            "EscalateReview",
            "requires an escalation sink",
        ),
    }
}

fn plan_update_branch(
    root: &Path,
    effect_index: u32,
    branch_name: &str,
    updates: &[UpdateCandidate],
    limits: ExecutablePlanLimits,
) -> Result<ExecutableEffectPlan> {
    validate_non_empty("branch_name", branch_name)?;
    validate_count("update_count", updates.len(), limits.max_updates_per_effect)?;

    let mut commands = Vec::with_capacity(updates.len().saturating_add(2));
    commands.push(ExecutableCommand {
        program: "git".to_owned(),
        args: vec!["switch".to_owned(), "-C".to_owned(), branch_name.to_owned()],
        working_directory: root.to_string_lossy().into_owned(),
        description: format!("create or reset update branch `{branch_name}`"),
        mutates_workspace: true,
    });
    for update in updates {
        commands.push(cargo_update_command(root, update)?);
    }
    commands.push(ExecutableCommand {
        program: "git".to_owned(),
        args: vec!["diff".to_owned(), "--name-only".to_owned()],
        working_directory: root.to_string_lossy().into_owned(),
        description: "list files changed by package updates".to_owned(),
        mutates_workspace: false,
    });

    Ok(ExecutableEffectPlan {
        effect_index,
        effect_kind: "WriteUpdateBranch".to_owned(),
        commands,
        deferred_reason: None,
    })
}

fn cargo_update_command(root: &Path, update: &UpdateCandidate) -> Result<ExecutableCommand> {
    if update.ecosystem != Ecosystem::Cargo {
        return Err(Error::InvalidPolicy {
            field: "update.ecosystem",
            reason: "only Cargo update commands are executable in this shell slice".to_owned(),
        });
    }
    validate_non_empty("dependency.name", &update.dependency.value)?;
    validate_non_empty("target_version", &update.target_version.value)?;
    let manifest_path = safe_relative_path(root, &update.manifest_path)?;
    Ok(ExecutableCommand {
        program: "cargo".to_owned(),
        args: vec![
            "update".to_owned(),
            "--manifest-path".to_owned(),
            manifest_path.to_string_lossy().into_owned(),
            "-p".to_owned(),
            update.dependency.value.clone(),
            "--precise".to_owned(),
            update.target_version.value.clone(),
        ],
        working_directory: root.to_string_lossy().into_owned(),
        description: format!(
            "update Cargo dependency `{}` to `{}`",
            update.dependency.value, update.target_version.value
        ),
        mutates_workspace: true,
    })
}

fn deferred(effect_index: u32, effect_kind: &str, reason: &str) -> Result<ExecutableEffectPlan> {
    Ok(ExecutableEffectPlan {
        effect_index,
        effect_kind: effect_kind.to_owned(),
        commands: Vec::new(),
        deferred_reason: Some(reason.to_owned()),
    })
}

fn shell_command(
    root: &Path,
    command: &str,
    description: String,
    mutates_workspace: bool,
) -> ExecutableCommand {
    ExecutableCommand {
        program: "sh".to_owned(),
        args: vec!["-c".to_owned(), command.to_owned()],
        working_directory: root.to_string_lossy().into_owned(),
        description,
        mutates_workspace,
    }
}

fn safe_relative_path(root: &Path, relative: &str) -> Result<PathBuf> {
    validate_non_empty("relative_path", relative)?;
    let candidate = Path::new(relative);
    if candidate.is_absolute() {
        return Err(Error::InvalidPolicy {
            field: "relative_path",
            reason: "path must be relative to repository root".to_owned(),
        });
    }
    if candidate
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err(Error::InvalidPolicy {
            field: "relative_path",
            reason: "path must not traverse outside repository root".to_owned(),
        });
    }
    Ok(root.join(candidate))
}

fn patch_path_for_branch(root: &Path, branch_name: &str) -> Result<PathBuf> {
    let mut safe_name = String::with_capacity(branch_name.len());
    for character in branch_name.chars() {
        if character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.') {
            safe_name.push(character);
            continue;
        }
        safe_name.push('-');
    }
    validate_non_empty("patch_branch_name", &safe_name)?;
    Ok(root.join(format!("depbot-{safe_name}.patch")))
}

fn validate_existing_root(root: &Path) -> Result<()> {
    if root.is_dir() {
        return Ok(());
    }
    Err(Error::InvalidPolicy {
        field: "repository_root",
        reason: "repository root must be an existing directory".to_owned(),
    })
}

fn validate_positive(field: &'static str, value: u32) -> Result<()> {
    if value > 0 {
        return Ok(());
    }
    Err(Error::InvalidBound { field })
}

fn validate_non_empty(field: &'static str, value: &str) -> Result<()> {
    if !value.is_empty() {
        return Ok(());
    }
    Err(Error::InvalidPolicy {
        field,
        reason: "value must not be empty".to_owned(),
    })
}

fn validate_count(field: &'static str, actual: usize, max: u32) -> Result<()> {
    let actual_u32 = bounded_u32(field, actual)?;
    if actual_u32 <= max {
        return Ok(());
    }
    Err(Error::BoundExceeded {
        field,
        actual: actual_u32,
        max,
    })
}

fn bounded_u32(field: &'static str, value: usize) -> Result<u32> {
    u32::try_from(value).map_err(|_error| Error::BoundExceeded {
        field,
        actual: u32::MAX,
        max: u32::MAX,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    use depbot_core::{
        CheckCommand, DependencyName, PublicationMode, RiskLevel, UpdateKind, VersionText,
    };

    use super::*;

    static NEXT_TEST_DIRECTORY_ID: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn plans_executable_cargo_update_branch_commands() -> std::result::Result<(), String> {
        let root = create_test_directory("plans_executable_cargo_update_branch_commands")?;
        let effects = vec![Effect::WriteUpdateBranch {
            branch_name: "depbot/serde-1.0.1".to_owned(),
            updates: vec![sample_cargo_update()],
        }];

        let plans = plan_executable_effects(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        )
        .map_err(|error| error.to_string())?;

        assert_eq!(plans.len(), 1);
        let Some(plan) = plans.first() else {
            return Err("missing executable plan".to_owned());
        };
        assert_eq!(plan.effect_kind, "WriteUpdateBranch");
        assert_eq!(plan.commands.len(), 3);
        let Some(update_command) = plan.commands.get(1) else {
            return Err("missing cargo update command".to_owned());
        };
        assert_eq!(update_command.program, "cargo");
        assert!(update_command.args.iter().any(|arg| arg == "--precise"));
        assert!(update_command.mutates_workspace);

        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn rejects_non_cargo_update_for_executable_branch() -> std::result::Result<(), String> {
        let root = create_test_directory("rejects_non_cargo_update_for_executable_branch")?;
        let mut update = sample_cargo_update();
        update.ecosystem = Ecosystem::Npm;
        let effects = vec![Effect::WriteUpdateBranch {
            branch_name: "depbot/not-cargo".to_owned(),
            updates: vec![update],
        }];

        let result = plan_executable_effects(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "update.ecosystem",
                ..
            })
        ));
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn rejects_manifest_path_traversal() -> std::result::Result<(), String> {
        let root = create_test_directory("rejects_manifest_path_traversal")?;
        let mut update = sample_cargo_update();
        update.manifest_path = "../Cargo.toml".to_owned();
        let effects = vec![Effect::WriteUpdateBranch {
            branch_name: "depbot/path".to_owned(),
            updates: vec![update],
        }];

        let result = plan_executable_effects(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "relative_path",
                ..
            })
        ));
        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn plans_check_commands_and_defers_forge_effects() -> std::result::Result<(), String> {
        let root = create_test_directory("plans_check_commands_and_defers_forge_effects")?;
        let effects = vec![
            Effect::RunChecks {
                branch_name: "depbot/check".to_owned(),
                checks: vec![CheckCommand {
                    command: "cargo check --workspace --all-targets".to_owned(),
                }],
            },
            Effect::OpenChangeRequest {
                draft: depbot_core::ChangeRequestDraft {
                    title: "Update serde".to_owned(),
                    body: "Generated by depbot.".to_owned(),
                    branch_name: "depbot/check".to_owned(),
                    mode: PublicationMode::PatchSeries,
                },
            },
        ];

        let plans = plan_executable_effects(
            &root,
            &effects,
            ExecutablePlanLimits::conservative_default(),
        )
        .map_err(|error| error.to_string())?;

        assert_eq!(plans.len(), 2);
        let Some(check_plan) = plans.first() else {
            return Err("missing check plan".to_owned());
        };
        assert_eq!(check_plan.commands.len(), 1);
        let Some(check_command) = check_plan.commands.first() else {
            return Err("missing check command".to_owned());
        };
        assert_eq!(check_command.program, "sh");
        let Some(forge_plan) = plans.get(1) else {
            return Err("missing forge plan".to_owned());
        };
        assert!(forge_plan.commands.is_empty());
        assert!(forge_plan.deferred_reason.is_some());

        fs::remove_dir_all(root).map_err(|error| error.to_string())?;
        Ok(())
    }

    fn sample_cargo_update() -> UpdateCandidate {
        UpdateCandidate {
            dependency: DependencyName {
                value: "serde".to_owned(),
            },
            ecosystem: Ecosystem::Cargo,
            manifest_path: "Cargo.toml".to_owned(),
            current_version: VersionText {
                value: "1.0.0".to_owned(),
            },
            target_version: VersionText {
                value: "1.0.1".to_owned(),
            },
            update_kind: UpdateKind::Patch,
            risk: RiskLevel::Low,
        }
    }

    fn create_test_directory(name: &str) -> std::result::Result<PathBuf, String> {
        let id = NEXT_TEST_DIRECTORY_ID.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("depbot-{name}-{}-{id}", std::process::id()));
        if root.exists() {
            fs::remove_dir_all(&root).map_err(|error| error.to_string())?;
        }
        fs::create_dir_all(&root).map_err(|error| error.to_string())?;
        Ok(root)
    }
}
