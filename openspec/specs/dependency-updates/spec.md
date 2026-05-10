# dependency-updates Specification

## Purpose
TBD - created by archiving change define-hermes-changebot-architecture. Update Purpose after archive.
## Requirements
### Requirement: Manifest Discovery Observations [r[dependency-updates.manifest-discovery]]

The system SHALL represent dependency manifests as neutral observations containing ecosystem, manifest path, dependency declarations, lockfile relationship, and parser diagnostics.

#### Scenario: Discovery is separated from planning [r[dependency-updates.manifest-discovery.scenario.discovery-observations]]

- GIVEN a shell adapter scans a repository filesystem
- WHEN it finds supported manifests
- THEN it returns manifest observations to the core
- AND the core plans from those observations without reading files directly

#### Scenario: Unsupported manifest is preserved [r[dependency-updates.manifest-discovery.scenario.unsupported-manifest]]

- GIVEN a repository contains an unsupported manifest type
- WHEN discovery reports it
- THEN the core records the unsupported manifest as a diagnostic
- AND it does not silently ignore the repository state

### Requirement: Update Planning [r[dependency-updates.update-planning]]

The core MUST plan dependency updates from observations, policy, and explicitly supplied release metadata. Plans SHALL include update candidates, grouping decisions, required checks, risk classification, and effect descriptions.

#### Scenario: Minor update plan [r[dependency-updates.update-planning.scenario.minor-update]]

- GIVEN a dependency with a newer compatible minor version and passing policy constraints
- WHEN planning evaluates the candidate
- THEN the plan includes a bounded update proposal
- AND required checks are attached before any change request can be opened

#### Scenario: Major update escalation [r[dependency-updates.update-planning.scenario.major-update-escalation]]

- GIVEN a dependency with a major-version update
- WHEN policy requires agent or human review for major updates
- THEN the plan emits a Hermes review or escalation effect
- AND it does not auto-apply the update until the review result is accepted

### Requirement: Check Policy [r[dependency-updates.check-policy]]

The system MUST select verification commands from explicit project policy and detected ecosystem capabilities rather than hidden defaults.

#### Scenario: Checks are required before publication [r[dependency-updates.check-policy.scenario.required-before-change-request]]

- GIVEN an update branch has been generated
- WHEN the shell prepares to open or update a change request
- THEN required checks from the plan have run or are recorded as intentionally unavailable
- AND failed checks prevent automatic publication unless policy explicitly allows draft publication

### Requirement: Executable Update Effects [r[dependency-updates.executable-update-effects]]

The shell MUST translate dependency update effects into bounded executable command plans before any non-dry-run workspace mutation is allowed. Direct workspace mutation MUST remain disabled for guarded execution. When executing a preflighted plan, the CLI MUST require an explicit isolated Git worktree, MUST record bounded setup, effect, and cleanup command results, MUST preserve a bounded changed-file and diff-stat summary before cleanup, MUST prepare a deterministic Git commit for changed isolated worktrees when change request draft data is present, MUST prepare forge-neutral change request draft data from verified execution evidence without publishing it, and MUST attempt configured cleanup after setup or effect failure.

#### Scenario: Dry-run explains local update commands [r[dependency-updates.executable-update-effects.scenario.dry-run-commands]]

- GIVEN a dependency update plan with a Cargo update branch effect, check effect, and patch-series effect
- WHEN `changebot apply --dry-run` evaluates the plan
- THEN it reports the Git branch command, Cargo update commands, check commands, patch-series command, and any forge-neutral change request draft preparation that would run
- AND Hermes, escalation, and concrete review publication effects remain explicitly deferred until concrete clients are configured

#### Scenario: Preflight blocks unsafe execution [r[dependency-updates.executable-update-effects.scenario.preflight-blocks]]

- GIVEN an executable command plan that would mutate the workspace
- WHEN the shell evaluates execution preflight
- THEN it checks git availability, cargo availability when Cargo commands are present, Git repository detection, clean worktree state for direct workspace mutation, isolated worktree target safety when requested, and deferred client requirements
- AND it reports a structured blocked status instead of allowing execution when any required preflight check fails

#### Scenario: Unsupported executable update fails closed [r[dependency-updates.executable-update-effects.scenario.unsupported-update]]

- GIVEN an executable update branch effect containing an unsupported ecosystem or unsafe manifest path
- WHEN the shell builds executable command plans
- THEN it returns a structured policy error
- AND it does not produce a command that could mutate the workspace

#### Scenario: Isolated worktree planning protects the operator checkout [r[dependency-updates.executable-update-effects.scenario.isolated-worktree]]

- GIVEN an executable update plan and an explicit isolated Git worktree path
- WHEN `changebot apply --dry-run` builds the execution plan
- THEN it reports setup commands for `git worktree add`, runs mutating package commands in the isolated worktree path, and reports cleanup commands when cleanup is enabled
- AND it fails closed when the worktree target already exists or the base ref cannot be resolved

#### Scenario: Command runner records bounded phase results [r[dependency-updates.executable-update-effects.scenario.command-runner]]

- GIVEN a preflight-ready executable command plan with setup, effect, and cleanup commands
- WHEN the shell executes the plan
- THEN it records each command result with phase, exit status, exit code, and bounded stdout/stderr byte counts
- AND it marks oversized output, timed-out commands, and non-zero exits as failed execution
- AND it attempts cleanup commands after setup or effect failure before returning the final run status

#### Scenario: Guarded CLI execution is isolated [r[dependency-updates.executable-update-effects.scenario.guarded-isolated-execution]]

- GIVEN an executable update plan and `changebot apply --execute`
- WHEN the operator omits `--isolated-worktree`
- THEN the CLI fails closed before running commands
- AND when an isolated worktree is provided and preflight is ready, the CLI runs setup/effect/cleanup through the bounded command runner and returns a structured execution report
- AND it includes a bounded changed-file list, diff stat, deterministic prepared commit metadata, and prepared forge-neutral change request drafts captured before isolated worktree cleanup

#### Scenario: Isolated Cargo update execution mutates lockfiles and runs checks [r[dependency-updates.executable-update-effects.scenario.real-cargo-update]]

- GIVEN a Cargo update branch effect and a check effect against a repository with a Cargo lockfile
- WHEN guarded isolated execution runs the plan
- THEN the shell executes `cargo update --manifest-path ... --package ... --precise ...` in the isolated worktree
- AND it runs configured check commands after the update command
- AND the execution report records the changed lockfile, prepared Git commit metadata, and prepared change request draft evidence before cleanup

#### Scenario: Change request drafts are prepared from execution evidence [r[dependency-updates.executable-update-effects.scenario.change-request-draft-evidence]]

- GIVEN guarded isolated execution succeeds with an `OpenChangeRequest` effect and workspace changes
- WHEN the shell prepares local publication evidence
- THEN it creates one deterministic Git commit on the requested update branch before cleanup
- AND the execution report includes the commit id, branch name, subject, and committed file count
- AND each prepared forge-neutral draft includes the commit id and prepared branch evidence without publishing to a provider-specific forge

### Requirement: Update Grouping [r[dependency-updates.update-grouping]]

The core SHALL group updates according to explicit policy, ecosystem compatibility, risk level, and configured batch limits.

#### Scenario: Security update isolation [r[dependency-updates.update-grouping.scenario.security-isolation]]

- GIVEN a security update and several routine updates
- WHEN grouping policy marks security updates as isolated
- THEN the security update is planned in its own change request
- AND routine updates are planned separately within configured batch limits

### Requirement: Publish Prepared ChangeRequest [r[dependency-updates.publish-prepared-change-request]]

The shell MUST publish prepared ChangeRequest drafts to a concrete forge only after guarded isolated execution has produced verified commit evidence, bounded changed-file evidence, and required check evidence for the draft.

#### Scenario: Prepared draft can be published [r[dependency-updates.publish-prepared-change-request.scenario.publish-after-evidence]]

- GIVEN an isolated execution report with a prepared commit id, branch name, changed-file summary, check results, and ChangeRequest draft evidence
- WHEN explicit provider publication is enabled
- THEN the shell may pass the neutral draft to the configured forge adapter
- AND the publication report links the neutral ChangeRequest result back to the execution evidence

#### Scenario: Missing evidence blocks publication [r[dependency-updates.publish-prepared-change-request.scenario.missing-evidence-blocks]]

- GIVEN a ChangeRequest draft without prepared commit evidence or required check evidence
- WHEN the operator requests provider publication
- THEN the shell returns a structured blocked-publication error
- AND no provider adapter call is made

### Requirement: CLI prepared ChangeRequest publication [r[dependency-updates.cli-publish-prepared-change-request]]

The system MUST publish prepared change requests only through an explicit `changebot publish --execution-report <json> --config <json> (--dry-run | --execute)` workflow that consumes saved guarded apply reports. For providers whose change-request API requires a remote head branch, the publish workflow MUST validate pushed-ref evidence before token resolution or provider calls.

#### Scenario: Dry-run rejects missing remote branch evidence [r[cli-publish-workflow.scenario.missing-pushed-ref]]

- GIVEN a Forgejo or Gitea publication config and a guarded apply report with prepared draft and commit evidence but no pushed-ref evidence
- WHEN `changebot publish --dry-run` validates the report
- THEN publication fails before token resolution and before any provider call

#### Scenario: Dry-run accepts consistent pushed-ref evidence [r[cli-publish-workflow.scenario.pushed-ref-ready]]

- GIVEN a Forgejo or Gitea publication config whose head branch matches the prepared draft branch
- AND a guarded apply report whose prepared commit and draft include `refs/heads/<branch>` pushed-ref evidence for the prepared commit
- WHEN `changebot publish --dry-run` validates the report
- THEN publication readiness succeeds without resolving provider tokens or calling the provider

### Requirement: Explicit pushed ref evidence for guarded execution [r[dependency-updates.explicit-pushed-ref-evidence]]

Changebot MUST support opt-in pushed Git ref evidence for guarded dependency update execution reports without inferring ambient remotes.

#### Scenario: Explicit remote push succeeds [r[dependency-updates.explicit-pushed-ref-evidence.scenario.success]]

- GIVEN a successful isolated `apply --execute` run with prepared ChangeRequest draft evidence and an explicit push remote
- WHEN Changebot prepares the Git commit
- THEN it MUST push `HEAD` to `refs/heads/<draft-branch>` on the explicit remote
- AND the execution report MUST include bounded pushed-ref evidence linking the branch, ref, and commit id

#### Scenario: No push remains local only [r[dependency-updates.explicit-pushed-ref-evidence.scenario.no-ambient-default]]

- GIVEN no explicit push remote is configured
- WHEN Changebot runs guarded execution
- THEN it MUST NOT infer or call any remote
- AND the execution report MUST distinguish local commit evidence from pushed-ref evidence

#### Scenario: Push failure fails closed [r[dependency-updates.explicit-pushed-ref-evidence.scenario.failure]]

- GIVEN an explicit push remote that rejects or cannot receive the branch
- WHEN Changebot attempts the push
- THEN it MUST fail the guarded execution before provider publication
- AND cleanup MUST still run when cleanup-on-completion is enabled

### Requirement: Guarded Dependency Update Execution [r[guarded-dependency-update-execution]]
The system MUST support bounded dependency update execution that discovers update candidates, prepares an update branch, runs configured checks, and produces publication-ready change evidence without requiring forge publication.

#### Scenario: Candidate discovery is bounded and deterministic [r[guarded-dependency-update-execution.scenario.discovery-bounded]]
- GIVEN a repository with supported package manifests
- WHEN Changebot scans for dependency update candidates
- THEN it MUST cap manifest count, dependency count, candidate count, command output, and unsupported ecosystem diagnostics

#### Scenario: Update branch records evidence [r[guarded-dependency-update-execution.scenario.branch-evidence]]
- GIVEN an update candidate is selected
- WHEN Changebot applies the update in a repository worktree
- THEN it MUST write bounded evidence for files changed, commands executed, resulting commit identity, dirty state, and rollback or failure reason

#### Scenario: Publication is optional [r[guarded-dependency-update-execution.scenario.publication-optional]]
- GIVEN an update branch and check evidence exist
- WHEN no forge publication adapter is configured
- THEN Changebot MUST still emit a publication-ready draft artifact and MUST NOT require provider credentials

### Requirement: Nix Flake Dependency Updates [r[dependency-updates.nix-flake-updates]]

The system SHALL support Nix flakes as a bounded dependency update ecosystem alongside Cargo by discovering flake manifests, preserving lockfile observations, and translating selected Nix candidates into explicit shell command plans.

#### Scenario: Flake scan reports lock inputs [r[dependency-updates.nix-flake-updates.scenario.scan-lock-inputs]]

- GIVEN a repository contains `flake.nix` and `flake.lock`
- WHEN Changebot scans the repository
- THEN it reports a Nix manifest observation for `flake.nix`
- AND it records `flake.lock` as the lockfile
- AND it reports lock inputs as dependency declarations using bounded parser diagnostics for malformed lockfiles

#### Scenario: Nix update commands are explicit [r[dependency-updates.nix-flake-updates.scenario.executable-update]]

- GIVEN a Nix update candidate selected for a discovered flake input
- WHEN the shell builds executable update effects
- THEN it emits an explicit `nix flake update <input> --flake <flake-directory>` command
- AND the command is marked as mutating the workspace
- AND execution preflight checks that `nix` is available before running it

#### Scenario: Unsupported Nix paths fail closed [r[dependency-updates.nix-flake-updates.scenario.path-safety]]

- GIVEN a Nix update candidate with an absolute manifest path or parent traversal
- WHEN the shell builds executable command plans
- THEN it returns a structured policy error
- AND it does not produce a command that can mutate the workspace
