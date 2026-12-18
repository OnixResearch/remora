# hermes-orchestration Specification

## Purpose
TBD - created by archiving change define-hermes-remora-architecture. Update Purpose after archive.
## Requirements
### Requirement: CLI-Service First Integration [r[hermes-orchestration.cli-service-first]]

`remora` SHALL expose CLI/service commands that can run without a Hermes plugin. Hermes cron and external schedulers SHALL be able to invoke those commands directly.

#### Scenario: Cron invokes scan [r[hermes-orchestration.cli-service-first.scenario.cron-scan]]

- GIVEN a configured repository set and schedule
- WHEN Hermes cron invokes `remora scan` or an equivalent command
- THEN the command produces a bounded report of planned, applied, skipped, and escalated updates
- AND it does not require an installed Hermes plugin

### Requirement: Hermes Skill Policy [r[hermes-orchestration.skill-policy]]

The system MUST support a Hermes skill or project policy artifact that describes operator preferences, grouping rules, review tone, verification commands, and escalation criteria.

#### Scenario: Skill guides human-facing review [r[hermes-orchestration.skill-policy.scenario.review-guidance]]

- GIVEN the shell asks Hermes to draft a change-request description
- WHEN a remora operator skill is loaded
- THEN the prompt includes update policy, verification expectations, and review tone
- AND the generated description is validated before publication

### Requirement: Hermes Calls as Validated Effects [r[hermes-orchestration.validated-effects]]

The shell MUST validate and execute persisted Hermes reasoning effects through bounded reasoning CLI configuration while preserving serialized request/report compatibility and rejecting unsupported concrete CLI profiles before provider token lookup, provider calls, or reasoning process execution. When a configured primary or fallback reasoning attempt is invoked and then times out, exits nonzero, or fails response validation, Remora MUST persist bounded attempt evidence before failing closed.

#### Scenario: Configured Clankers reasoning for scheduled runs [r[hermes-orchestration.validated-effects.configured-clankers]]
- GIVEN an exported operator config with reasoning CLI profile `clankers` and binary `./clankers`
- WHEN a scheduled review run executes saved model reasoning effects without explicit CLI override flags
- THEN Remora MUST use the configured Clankers-compatible command template and still validate request bounds and typed JSON responses before accepting the result

#### Scenario: Command-line override precedence [r[hermes-orchestration.validated-effects.cli-override]]
- GIVEN operator config defaults select the supported Clankers reasoning CLI profile
- WHEN an operator passes explicit reasoning CLI flags for a run
- THEN the explicit flags MUST override the config defaults for that run without mutating the saved operator config
- AND the CLI profile override MUST still be `clankers`

#### Scenario: Repository-specific override selects alternate Clankers binary [r[hermes-orchestration.validated-effects.repository-override]]
- GIVEN a top-level reasoning config using Clankers
- AND a scheduled repository config with a complete reasoning override using the Clankers CLI profile and an explicit binary
- WHEN `review-schedule` prepares that repository's review item
- THEN the item MUST use the override command template and binary for its reasoning stage
- AND other scheduled repositories without overrides MUST continue to inherit the top-level Clankers config

#### Scenario: Invalid repository override fails before side effects [r[hermes-orchestration.validated-effects.invalid-repository-override]]
- GIVEN a scheduled repository config with an unsupported reasoning CLI profile
- WHEN operator config is validated
- THEN validation MUST fail before provider token lookup, provider calls, or reasoning process execution

#### Scenario: Neutral shell seam selects Clankers profile [r[hermes-orchestration.validated-effects.neutral-shell-seam]]
- GIVEN a configured Clankers reasoning CLI profile
- WHEN the shell builds and executes a reasoning request
- THEN the implementation uses neutral `Reasoning*` shell/client/config/runner abstractions instead of provider-specific `Hermes*` shell abstractions
- AND the selected command template still determines the Clankers argv shape
- AND existing serialized request/report compatibility is preserved

#### Scenario: Timeout attempt evidence is preserved [r[hermes-orchestration.validated-effects.timeout-attempt-evidence]]

- GIVEN a scheduled review run has extracted at least one bounded reasoning request
- AND the configured reasoning backend process is invoked
- WHEN the backend times out before producing an accepted typed response
- THEN Remora MUST write a reasoning report artifact that records the attempted role, profile, CLI, provider, model, status, and stable failure code
- AND the schedule item and root schedule report MUST reference that evidence instead of reporting an empty `reasoning_attempts` array
- AND the run MUST still fail closed without publishing comments or mutating repository state

#### Scenario: Fallback timeout counts are projected [r[hermes-orchestration.validated-effects.fallback-timeout-counts]]

- GIVEN a primary reasoning attempt fails and a configured fallback profile is invoked
- WHEN the fallback attempt times out, exits nonzero, or fails validation
- THEN Remora MUST mark the fallback attempt with `role = "fallback"` and the configured fallback profile name
- AND rollup/status/dashboard artifacts MUST increment reasoning attempt and fallback attempt counts while keeping accepted fallback counts at zero

#### Scenario: Token-free fake reasoner covers failure evidence [r[hermes-orchestration.validated-effects.fake-timeout-coverage]]

- GIVEN a test or Nix smoke config uses a local fake reasoner that deterministically times out or exits nonzero
- WHEN `review-schedule --execute --reasoning-execute` runs against that fixture
- THEN verification MUST assert the emitted failed-attempt report shape without requiring real GitHub, Codex, Qwen, or other provider credentials

### Requirement: Nickel Operator Policy [r[hermes-orchestration.nickel-policy]]

The system MUST support repo-local Nickel policy for external operator configuration while preserving Rust validation for core invariants and untrusted Hermes outputs; Nickel-authored human fixture policy MUST be freshness-checked against generated JSON before shell execution. Reasoning route profiles MUST be operator-configurable data rather than Rust-only built-in behavior when they affect production schedule execution.

#### Scenario: Operator-configured reasoning profile catalog [r[hermes-orchestration.nickel-policy.scenario.reasoning-profile-catalog]]

- GIVEN an operator config declares named reasoning profiles with bounded CLI, binary, model, provider, toolsets, timeout, environment, and isolated-home settings
- WHEN `review-schedule` resolves a top-level or per-repository reasoning policy with a `profile` or `fallbacks[]`
- THEN Remora MUST resolve those names from the config catalog before provider token lookup or reasoning process execution
- AND unsupported profile names MUST fail config validation before side effects

#### Scenario: Qwen profile can be primary or fallback [r[hermes-orchestration.nickel-policy.scenario.qwen-primary-or-fallback]]

- GIVEN the catalog contains a Qwen Clankers profile with isolated home and bounded `OLLAMA_HOST`
- WHEN an operator selects it as the primary `reasoning.profile`
- THEN schedule artifacts MUST report the selected Qwen model as the primary attempt when reasoning executes
- WHEN an operator selects it in `fallbacks[]`
- THEN schedule artifacts MUST continue to distinguish configured fallbacks from attempted fallback evidence

#### Scenario: Token-free fake profiles cover reasoning artifacts [r[hermes-orchestration.nickel-policy.scenario.fake-profile-smoke]]

- GIVEN a local fake reasoning profile is selected from the catalog
- WHEN schedule execute mode runs with no real provider credentials
- THEN tests or Nix smokes MUST verify accepted, nonzero, timeout, and invalid-response artifact shapes without invoking Codex, Qwen, GitHub, or publication effects

### Requirement: Plugin Deferred Until UX Gap [r[hermes-orchestration.plugin-deferred]]

A Hermes plugin MUST remain optional until CLI + cron + skill workflows reveal a concrete first-class UX or tool integration gap.

#### Scenario: Plugin not required for first implementation [r[hermes-orchestration.plugin-deferred.scenario.not-required-initially]]

- GIVEN the first implementation milestone
- WHEN scheduling, planning, applying, and reporting are implemented
- THEN they are available through CLI/service commands
- AND plugin installation is not required

#### Scenario: Plugin justified by concrete gap [r[hermes-orchestration.plugin-deferred.scenario.justified-later]]

- GIVEN operators need dashboard panels, native Hermes commands, webhook registration, or custom tools not practical through the CLI
- WHEN the gap is documented with user workflows
- THEN a plugin design can be proposed without moving core business logic into the plugin

### Requirement: Persisted orchestration stage reports [r[hermes-orchestration.persisted-stage-reports]]

Remora MUST provide a scheduler-friendly CLI orchestration command that writes bounded JSON artifacts for each completed stage under an explicit operator-provided state directory, including Hermes request and response artifacts when a generated plan contains Hermes reasoning effects.

#### Scenario: Cron dry-run persists plan and apply artifacts [r[hermes-orchestration.persisted-stage-reports.scenario.cron-dry-run]]

- GIVEN an explicit plan input JSON file, operator config JSON file, repository root, and state directory
- WHEN Hermes cron invokes the orchestration command in dry-run mode
- THEN Remora writes a plan artifact, an apply dry-run report artifact, and a final orchestration manifest artifact
- AND the manifest lists the generated artifact paths without requiring stdout scraping from intermediate commands

#### Scenario: Hermes request artifacts are fixed and bounded [r[hermes-orchestration.persisted-stage-reports.scenario.hermes-request-artifacts]]

- GIVEN a generated plan contains one or more `AskHermes` effects
- WHEN orchestration writes stage artifacts
- THEN Remora MUST persist a fixed `hermes-requests.json` artifact containing only bounded serialized Hermes requests
- AND the final orchestration manifest MUST list the artifact path without requiring stdout scraping

#### Scenario: Optional Hermes reasoning stage preserves explicit side-effect gates [r[hermes-orchestration.persisted-stage-reports.scenario.hermes-stage-gates]]

- GIVEN orchestration is asked to run a Hermes stage
- WHEN `--hermes-dry-run` is supplied
- THEN Remora MUST validate every extracted request and persist a `hermes-report.json` artifact without invoking Hermes
- WHEN `--hermes-execute` is supplied
- THEN Remora MUST invoke the bounded Hermes shell client for each extracted request and persist only validated typed responses
- AND Remora MUST reject invocations that request both Hermes modes

#### Scenario: Optional publish stage preserves guarded evidence gates [r[hermes-orchestration.persisted-stage-reports.scenario.publish-gates]]

- GIVEN orchestration is asked to publish after apply
- WHEN the apply stage did not produce a guarded execution report acceptable to the provider
- THEN Remora MUST fail closed using the same publication validation rules as `remora publish`
- AND it MUST NOT resolve provider tokens or call forge providers before those rules pass

#### Scenario: No ambient scheduler defaults [r[hermes-orchestration.persisted-stage-reports.scenario.no-ambient-defaults]]

- GIVEN a cron invocation omits the state directory or required input paths
- WHEN the orchestration command starts
- THEN Remora MUST reject the invocation before running mutable stages
- AND it MUST NOT infer repository remotes, provider tokens, or output locations from ambient environment state

### Requirement: Extraction radar reasoning [r[hermes-orchestration.extraction-radar-reasoning]]

Remora MUST support optional validated neutral-reasoning classification for bounded extraction-radar candidates while preserving deterministic filtering/ranking before any reasoning call and fail-closed response validation after the call.

#### Scenario: Reasoning request is bounded [r[hermes-orchestration.extraction-radar-reasoning.bounded-request]]

- GIVEN extraction radar has ranked candidates and policy enables reasoning for at most a configured candidate limit
- WHEN Remora prepares reasoning requests
- THEN each request MUST include only bounded candidate metadata, workspace-relative paths, selected-text digests or bounded snippets, ranking evidence, and explicit classification schema
- AND it MUST NOT include provider credentials, raw scanner payloads, unbounded source files, or absolute private paths

#### Scenario: Classification schema is validated [r[hermes-orchestration.extraction-radar-reasoning.validated-response]]

- GIVEN a reasoning backend returns a candidate classification
- WHEN the shell validates the response
- THEN it MUST accept only known classifications such as `extract_shared_library`, `extract_test_fixture`, `create_pattern_doc`, `keep_separate`, or `needs_human_review`
- AND it MUST require bounded rationale, shared-invariant notes, divergence-risk notes, and confidence before the classification influences the extraction report

#### Scenario: Reasoning is optional and report-only [r[hermes-orchestration.extraction-radar-reasoning.optional-report-only]]

- GIVEN reasoning is disabled or the configured reasoning backend is unavailable
- WHEN extraction radar runs
- THEN Remora MUST still be able to write deterministic non-reasoned candidate/report/dashboard artifacts
- AND if reasoning was requested but failed validation, the report MUST record a structured reasoning diagnostic without mutating repositories or publishing forge comments

#### Scenario: Reasoning artifacts are fixed [r[hermes-orchestration.extraction-radar-reasoning.artifacts]]

- GIVEN extraction radar prepares or executes reasoning requests
- WHEN the run writes artifacts
- THEN Remora MUST persist `extraction-reasoning-requests.json` and, when applicable, `extraction-reasoning-report.json` under the explicit state directory
- AND the final extraction report and dashboard MUST reference those source artifact paths rather than requiring stdout scraping

### Requirement: Tiger Style quality reasoning [r[hermes-orchestration.tigerstyle-quality-reasoning]]

Remora MUST treat any reasoning over Tiger Style quality findings as an optional shell-executed validated effect over bounded summaries, not as a replacement for deterministic finding validation, aggregation, or operator policy enforcement.

#### Scenario: Reasoning receives bounded quality summaries [r[hermes-orchestration.tigerstyle-quality-reasoning.scenario.bounded-input]]

- GIVEN Tiger Style quality radar has produced validated findings and summaries
- WHEN policy enables optional reasoning classification
- THEN the reasoning request MUST include only bounded finding metadata, aggregate counts, selected rationale fields, and explicit classification schema
- AND it MUST NOT include raw stdout, raw stderr, raw source files, credentials, environment variables, or unbounded snippets

#### Scenario: Malformed reasoning response fails closed [r[hermes-orchestration.tigerstyle-quality-reasoning.scenario.fail-closed-response]]

- GIVEN a reasoning backend returns a malformed, oversized, unsupported, or schema-invalid classification response
- WHEN the shell validates the response
- THEN Remora MUST reject the response and preserve the deterministic Tiger Style report
- AND it MUST NOT publish comments, change gate status, apply fixes, or mutate source based on the invalid response

#### Scenario: Reasoning classification remains advisory [r[hermes-orchestration.tigerstyle-quality-reasoning.scenario.advisory-classification]]

- GIVEN deterministic Tiger Style findings have configured gate or alert thresholds
- WHEN optional reasoning classifies findings as remediation-priority, human-review-required, likely-false-positive, extraction-related, or keep-separate
- THEN the report MAY include the bounded validated classifications
- AND gate/fail status MUST still be derived from explicit operator policy and deterministic findings unless a later OpenSpec adds a stricter policy

### Requirement: Radar correlation reasoning [r[hermes-orchestration.radar-correlation-reasoning]]

Remora MUST treat any reasoning over radar-correlation results as an optional shell-executed validated effect over bounded summaries, not as a replacement for deterministic overlap computation, quality-weighted ranking, or operator policy enforcement.

#### Scenario: Reasoning receives bounded correlated summaries [r[hermes-orchestration.radar-correlation-reasoning.scenario.bounded-input]]

- GIVEN radar correlation has produced deterministic prioritized candidates and policy enables reasoning for at most a configured candidate limit
- WHEN Remora prepares advisory reasoning requests
- THEN each request MUST include only bounded candidate metadata, repository/file/span summaries, score components, lint/group/severity counts, overlap reason codes, source artifact references, and an explicit classification schema
- AND it MUST NOT include raw source files, raw scanner payloads, raw stdout, raw stderr, credentials, environment variables, unbounded snippets, or ambient absolute paths

#### Scenario: Malformed reasoning response fails closed [r[hermes-orchestration.radar-correlation-reasoning.scenario.fail-closed-response]]

- GIVEN a reasoning backend returns a malformed, oversized, unsupported, or schema-invalid radar-correlation classification response
- WHEN the shell validates the response
- THEN Remora MUST reject the response and preserve the deterministic radar-correlation report
- AND it MUST NOT publish comments, change gate status, apply fixes, mutate source, or alter deterministic ranking based on the invalid response

#### Scenario: Reasoning artifacts are fixed [r[hermes-orchestration.radar-correlation-reasoning.scenario.fixed-artifacts]]

- GIVEN radar correlation prepares or executes reasoning requests
- WHEN the run writes artifacts
- THEN Remora MUST persist `radar-correlation-reasoning-requests.json` and, when applicable, `radar-correlation-reasoning-report.json` under the explicit state directory
- AND the final radar-correlation report and dashboard MUST reference those source artifact paths rather than requiring stdout scraping

### Requirement: Operator stint artifacts [r[hermes-orchestration.operator-stint-artifacts]]

Remora MUST support a shell-side operator stint workflow that writes bounded, scheduler-friendly artifacts describing the stint objective, selected workflow, repo context snapshot, active OpenSpec queue summary, budget state, stage receipts, and final status under an explicit operator-provided state directory.

#### Scenario: Autonomous stint writes resume packet [r[hermes-orchestration.operator-stint-artifacts.scenario.resume-packet]]

- GIVEN an operator starts an autonomous Remora stint with an explicit repository root and state directory
- WHEN the stint records its initial context
- THEN Remora MUST write a bounded `repo-resume.json` artifact containing branch/ref status, active OpenSpec names and task counts, configured verification commands or policy references, known latest dashboard pointers, and redacted environment metadata
- AND it MUST NOT require scraping chat transcripts or human prose summaries to resume the next run

#### Scenario: Budget threshold checkpoints instead of mutating [r[hermes-orchestration.operator-stint-artifacts.scenario.budget-checkpoint]]

- GIVEN a stint has reached a configured tool, time, context, or stage budget threshold
- WHEN a mutable stage would otherwise start
- THEN Remora MUST write a checkpointed stint status with the blocked stage, current artifacts, and one recommended next action
- AND it MUST NOT execute new mutable repository, forge, or reasoning side effects unless an explicit resume invocation supplies the checkpoint state

#### Scenario: Operator status works before schedule exists [r[hermes-orchestration.operator-stint-artifacts.scenario.operator-status-without-schedule]]

- GIVEN `operator-stint` has written a valid `operator-stint.json` under an explicit operator state directory
- AND the requested review-schedule state directory has no schedule summary or pre-run-failure artifacts yet
- WHEN the operator runs `review-schedule status --operator-state-dir <operator-dir>`
- THEN Remora MUST return a bounded operator-only status report instead of failing on the missing schedule summary
- AND fail-on selectors for operator receipt health MUST still produce a nonzero exit when matched

#### Scenario: Operator stint sample input is generated [r[hermes-orchestration.operator-stint-artifacts.scenario.sample-input]]

- GIVEN an operator needs to start a fresh stint without hand-authoring the full `OperatorStint` JSON shape
- WHEN the operator runs `operator-stint sample` with explicit repository or output overrides
- THEN Remora MUST emit a bounded valid `OperatorStint` JSON document that the existing `operator-stint --input` path accepts
- AND the sample path MUST NOT discover provider credentials, tokens, remotes, or mutable output locations from ambient environment state

### Requirement: Policy maintenance suggestions [r[hermes-orchestration.policy-maintenance-suggestions]]

Remora MUST treat post-run policy, documentation, memory, and skill maintenance as bounded operator-visible suggestions unless a later explicit side-effect gate authorizes applying them.

#### Scenario: Skill suggestion is report-only [r[hermes-orchestration.policy-maintenance-suggestions.scenario.report-only]]

- GIVEN a stint encounters a reusable command, pitfall, or project convention
- WHEN post-run review is written
- THEN Remora MAY include a bounded skill or policy suggestion with rationale, target scope, and supporting receipt paths
- AND it MUST NOT mutate global Hermes memory, global skills, or repo policy files without a separate explicit apply command or operator-reviewed patch

### Requirement: External analysis adapter orchestration [r[hermes-orchestration.external-analysis-adapter-orchestration]]

Remora MUST expose scheduler-friendly shell/CLI orchestration for importing configured external analysis tool artifacts under explicit input and state paths, producing bounded reports without stdout scraping or ambient checkout discovery.

#### Scenario: Import writes fixed artifacts [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.fixed-artifacts]]

- GIVEN an operator supplies an explicit external analysis config, one or more input artifact paths, and a state directory
- WHEN Remora imports external analysis observations
- THEN it MUST write a fixed external-analysis import report artifact under the state directory
- AND the report MUST include accepted, rejected, truncated, unsupported, and diagnostic counts plus source artifact references
- AND the command MUST NOT infer tool paths, repository roots, credentials, or output locations from ambient environment state

#### Scenario: Vericoder fixture import is report-only [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.vericoder-fixture-report-only]]

- GIVEN an operator supplies a Vericoder-style fixture artifact containing bounded proof, trajectory, oracle, span, digest, and provenance evidence
- WHEN Remora imports the artifact in dry-run or fixture mode
- THEN the command MUST validate and persist normalized report-only observations
- AND it MUST NOT invoke Vericoder, mutate repositories, publish forge comments, mark gates passed, or require credentials

#### Scenario: Optional tool execution preserves adapter bounds [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.optional-tool-execution]]

- GIVEN a later implementation enables explicit execution for a supported external analysis tool profile
- WHEN the operator requests execution
- THEN Remora MUST execute only a bounded, configured command template for that profile
- AND it MUST accept only validated normalized artifacts from the tool output path before writing reports or passing observations to core workflows
- AND malformed, oversized, missing, or schema-invalid tool output MUST fail closed with a structured diagnostic artifact

#### Scenario: Radar correlation accepts import report handoff [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.radar-accepts-import-report-handoff]]

- GIVEN an operator has run `remora external-analysis` and has an `external-analysis-report.json` summary whose bounded input lists normalized `remora.external-analysis.v1` artifact paths
- WHEN the operator configures `radar-correlate` `external_analysis` with the summary report path
- THEN Remora MUST resolve the listed normalized artifact paths and validate those artifacts before correlation
- AND direct normalized external-analysis artifact paths MUST continue to work
- AND malformed summaries, missing referenced artifacts, oversized referenced artifacts, or unsupported referenced artifact schemas MUST fail closed without granting mutation, publication, or gate authority

#### Scenario: Captured Vericoder trajectory wrapper [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.captured-vericoder-wrapper]]

- GIVEN an operator has an explicit captured Vericoder trajectory record with schema `vericoder.trajectory-record.v1`
- AND the operator supplies bounded Remora correlation metadata including repository id and trajectory digest
- WHEN the operator runs the Vericoder wrapper helper
- THEN Remora MUST write a validated `remora.external-analysis.v1` artifact containing Vericoder provenance, source artifact refs, proof trajectory/oracle observation evidence, and no-mutation evidence
- AND the helper MUST NOT invoke Vericoder, inspect ambient repository state, mutate repositories, publish forge comments, create branches, mark gates passed, or require credentials
- AND malformed records, unsupported schemas, missing required span/proof fields, oversized inputs, or invalid generated artifacts MUST fail closed before downstream import or correlation

#### Scenario: Radar demo exercises captured Vericoder wrapper [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.radar-demo-vericoder-wrapper]]

- GIVEN an operator requests a radar demo fixture with Vericoder-wrapper external evidence
- WHEN Remora writes or runs the fixture
- THEN it MUST create an explicit captured `vericoder.trajectory-record.v1` fixture, wrapper output path, wrapper report path, and downstream external-analysis/radar configs
- AND `--run` MUST execute the wrapper helper before importing external-analysis artifacts and correlating radar evidence
- AND the demo MUST NOT invoke Vericoder, inspect ambient repositories, mutate repositories, publish forge comments, create branches, mark gates passed, or require credentials

### Requirement: External analysis correlation readiness [r[hermes-orchestration.external-analysis-correlation-readiness]]

Remora MUST make external analysis observations available to deterministic radar/report correlation through stable artifact ids, normalized spans, selected-text digests, repository refs, and bounded reason codes.

#### Scenario: Correlation uses normalized evidence keys [r[hermes-orchestration.external-analysis-correlation-readiness.scenario.normalized-keys]]

- GIVEN extraction-radar candidates, Tiger Style findings, and external-analysis observations share repository refs, normalized paths/spans, selected-text digests, or source artifact ids
- WHEN Remora computes report/dashboard correlation
- THEN it MUST join observations only through validated normalized keys and bounded evidence references
- AND it MUST NOT inspect raw source files, raw scanner payloads, or raw tool stdout during correlation

#### Scenario: External evidence remains advisory [r[hermes-orchestration.external-analysis-correlation-readiness.scenario.advisory-evidence]]

- GIVEN external analysis observations correlate with extraction or quality findings
- WHEN Remora writes prioritized reports or optional reasoning requests
- THEN the report MAY include bounded external evidence summaries and source artifact references
- AND deterministic ranking, gate status, publication, or mutation behavior MUST remain governed by explicit Remora policy unless a later OpenSpec changes that authority

### Requirement: Radar correlation sample config [r[hermes-orchestration.radar-correlation-sample-config]]

Remora MUST provide a scheduler-friendly `radar-correlate sample` command that emits a bounded example radar correlation config from explicit operator-supplied artifact paths.

#### Scenario: Sample writes usable config [r[hermes-orchestration.radar-correlation-sample-config.scenario.usable-config]]

- GIVEN an operator supplies an extraction candidates path, Tiger Style repository id/path, and optionally an external-analysis artifact or import report path
- WHEN the operator runs `remora radar-correlate sample` with stdout or `--output` mode
- THEN Remora MUST emit JSON accepted by `remora radar-correlate --config`
- AND the sample MUST NOT read artifacts, infer repository roots, invoke tools, mutate source files, or require credentials

### Requirement: Tiger Style radar sample config [r[hermes-orchestration.tigerstyle-radar-sample-config]]

Remora MUST provide a scheduler-friendly `tigerstyle-radar sample` command that emits a bounded valid Tiger Style radar config from explicit operator-supplied paths and policy options.

#### Scenario: Sample emits accepted config [r[hermes-orchestration.tigerstyle-radar-sample-config.scenario.accepted-config]]

- GIVEN an operator supplies an explicit repository root and optionally a fixture path, tool version, profile, thresholds, and output path
- WHEN the operator runs `remora tigerstyle-radar sample` in stdout or `--output` mode
- THEN Remora MUST emit JSON accepted by `remora tigerstyle-radar --config`
- AND the generated config MUST use canonical Tiger Style policy field names and serde enum values
- AND the sample command MUST NOT read repositories or fixtures, invoke Tiger Style, infer remotes, inspect credentials, mutate files outside `--output`, or require network access

### Requirement: Radar config lint [r[hermes-orchestration.radar-config-lint]]

Remora MUST expose a read-only config lint command for radar pipeline configuration JSON so operators can validate existing configs, their explicit artifact handoffs, and bounded machine-readable diagnostics before running effectful pipeline stages.

#### Scenario: Valid radar pipeline configs pass lint [r[hermes-orchestration.radar-config-lint.scenario.valid-configs]]

- GIVEN explicit config files for extraction-radar, Tiger Style radar, external-analysis import, and radar correlation
- AND any artifact paths referenced by those configs point at the expected bounded artifact kind or supported captured input shape
- WHEN the operator runs `remora config lint --kind <kind> --input <config.json>` for each supported kind
- THEN Remora MUST deserialize and validate the config using the corresponding runtime bounds and policy validation
- AND it MUST read only the explicit artifact paths named by the selected config to validate path existence, size bounds, and artifact kind/schema compatibility
- AND it MUST return a bounded JSON report containing the command, kind, input path, status, diagnostic count, and structured diagnostic array
- AND it MUST NOT run scanners, Tiger Style, external analysis tools, reasoning backends, radar correlation, provider calls, or repository mutations

#### Scenario: Stale Tiger Style policy fails closed [r[hermes-orchestration.radar-config-lint.scenario.stale-tigerstyle-policy]]

- GIVEN a Tiger Style radar config that uses stale policy fields or unsupported profile casing
- WHEN the operator runs `remora config lint --kind tigerstyle-radar --input <config.json>`
- THEN Remora MUST fail closed before running Tiger Style or reading repository contents
- AND the diagnostic MUST identify the invalid config field through the existing typed validation error path

#### Scenario: Artifact kind mismatch fails closed [r[hermes-orchestration.radar-config-lint.scenario.artifact-kind-mismatch]]

- GIVEN a syntactically valid radar pipeline config whose explicit artifact path points at the wrong handoff kind, an unsupported schema, a missing file, or an import report that references invalid normalized artifacts
- WHEN the operator runs `remora config lint --kind <kind> --input <config.json> --output <report.json>`
- THEN Remora MUST fail closed through a bounded typed validation error before running any pipeline stage
- AND it MUST persist a bounded JSON report with `status=error`, `diagnostic_count`, and at least one diagnostic containing stable `code`, `field`, `artifact_role`, optional `path`, and human `message` fields
- AND the diagnostic MUST identify the mismatched config field or artifact role without requiring operators to parse human prose
- AND the command MUST NOT infer replacement paths from ambient state or mutate any source, state, or provider artifact other than the explicit report output path

#### Scenario: Unsupported kind fails closed [r[hermes-orchestration.radar-config-lint.scenario.unsupported-kind]]

- GIVEN a config lint invocation with an unsupported kind
- WHEN the command starts
- THEN Remora MUST reject the invocation before reading unrelated files or inferring config shape from ambient paths

### Requirement: Nickel typed pipeline config generation [r[hermes-orchestration.nickel-pipeline-config-generation]]

Remora MUST provide a repo-local Nickel-authored pipeline configuration surface that uses Nickel static type annotations and runtime contracts to generate bounded radar/external-analysis stage config JSON from one human-authored pipeline model.

#### Scenario: Nickel typing rejects malformed pipeline authorship [r[hermes-orchestration.nickel-pipeline-config-generation.scenario.typecheck-rejects-malformed]]

- GIVEN a human-authored Nickel pipeline config with malformed field types, missing required records, or unsupported enum values
- WHEN the operator runs Nickel typechecking/export
- THEN the Nickel layer MUST fail before writing stage config JSON
- AND Remora MUST NOT infer replacement values from ambient repository, state, provider, or scheduler context

#### Scenario: Nickel contracts enforce bounded operator inputs [r[hermes-orchestration.nickel-pipeline-config-generation.scenario.contracts-enforce-bounds]]

- GIVEN a Nickel pipeline config with empty repository ids, absolute or parent-traversing paths, invalid `sha256:` digests, stale Tiger Style policy keys, or non-positive bounds
- WHEN the config is evaluated for export
- THEN Nickel contracts MUST reject the invalid operator-authored values with actionable diagnostics
- AND secrets, provider tokens, external tool payloads, and unbounded source snippets MUST NOT be accepted as pipeline policy fields

#### Scenario: Export derives all stage configs from one model [r[hermes-orchestration.nickel-pipeline-config-generation.scenario.derived-stage-configs]]

- GIVEN a valid typed Nickel pipeline model with explicit root/state/output paths, repository ids, external source kind, and policy bounds
- WHEN the operator exports the pipeline configs
- THEN the export MUST produce bounded JSON for extraction radar, Tiger Style radar, external-analysis import or wrapper handoff, and radar correlation using consistent derived artifact paths
- AND the export SHOULD include a bounded manifest or documented lint order for downstream validation

### Requirement: Nickel pipeline exports remain Rust-validated [r[hermes-orchestration.nickel-pipeline-config-rust-validation]]

Remora MUST treat Nickel-generated pipeline configs as operator-authored input that still passes through existing Rust `config lint` shape, semantic artifact, and structured diagnostic validation before any pipeline stage executes.

#### Scenario: Rust lint validates Nickel exports in dependency order [r[hermes-orchestration.nickel-pipeline-config-rust-validation.scenario.lint-exported-configs]]

- GIVEN Nickel has exported stage config JSON files for a pipeline
- WHEN the operator or test harness runs `remora config lint` for each stage in dependency order
- THEN Remora MUST validate each exported config through the same typed Rust validators and explicit artifact path checks used for hand-authored JSON
- AND any `--output` lint report MUST preserve stable diagnostic codes, fields, artifact roles, optional paths, and human messages

#### Scenario: Nickel does not replace core validation [r[hermes-orchestration.nickel-pipeline-config-rust-validation.scenario.core-validation-remains-rust-owned]]

- GIVEN persisted artifacts, external-analysis observations, reasoning responses, and radar correlation results produced after Nickel export
- WHEN Remora ingests or correlates those values
- THEN `remora-core` and shell-boundary Rust validators MUST remain the authority for schemas, bounds, provenance, and fail-closed behavior
- AND Nickel MUST NOT become a dependency of `remora-core` or the deterministic hot path

#### Scenario: Export is read-only except explicit output files [r[hermes-orchestration.nickel-pipeline-config-rust-validation.scenario.export-read-only]]

- GIVEN an operator exports a Nickel pipeline config
- WHEN Nickel evaluation or any helper wrapper writes generated config files
- THEN the operation MUST write only explicit requested config/manifest paths
- AND it MUST NOT execute scanners, reasoning CLIs, forge providers, repository mutations, or external tool runtimes

### Requirement: Pipeline manifest lint command [r[hermes-orchestration.pipeline-lint-manifest-command]]

Remora MUST provide a read-only `pipeline lint` command that validates a bounded exported pipeline manifest and runs existing config lint validation for the manifest's explicit stage config paths in dependency order.

#### Scenario: Lint explicit manifest order [r[hermes-orchestration.pipeline-lint-manifest-command.scenario.lint-explicit-order]]

- GIVEN a pipeline manifest with supported schema version, explicit `config_exports`, and `lint_order` entries for extraction-radar, tigerstyle-radar, external-analysis, and radar-correlate
- WHEN the operator runs `remora pipeline lint --manifest <manifest.json>`
- THEN Remora MUST run the same Rust config-lint validators for each listed stage in the manifest lint order
- AND Remora MUST emit a bounded aggregate report with one stage result per linted config

#### Scenario: Reject manifest drift [r[hermes-orchestration.pipeline-lint-manifest-command.scenario.reject-manifest-drift]]

- GIVEN a manifest with an unsupported schema version, duplicate stage kind, unknown stage kind, missing export for an ordered stage, or mismatched order/export kind
- WHEN the operator runs pipeline lint
- THEN Remora MUST reject the manifest before inferring replacement paths from ambient repository or state directories
- AND the rejection MUST preserve stable structured diagnostic fields when an output report is requested

#### Scenario: Preserve stage diagnostics [r[hermes-orchestration.pipeline-lint-manifest-command.scenario.preserve-stage-diagnostics]]

- GIVEN a manifest whose stage config path points at a semantically invalid config or wrong artifact kind
- WHEN pipeline lint reaches that stage
- THEN Remora MUST surface the existing `config lint` diagnostic code, field, artifact role, optional path, severity, and human message in the aggregate report
- AND Remora MUST return nonzero without running Nickel, scanners, reasoning CLIs, forge providers, repository mutations, or external tool runtimes

#### Scenario: Aggregate output is explicit [r[hermes-orchestration.pipeline-lint-manifest-command.scenario.aggregate-output-explicit]]

- GIVEN a pipeline lint invocation with `--output <report.json>`
- WHEN validation succeeds or fails with enough manifest context to report
- THEN Remora MUST write only that explicit bounded aggregate report path
- AND Remora MUST NOT write per-stage reports unless they are explicitly requested by another command

### Requirement: Manifest-driven pipeline execution [r[pipeline-run-manifest]]

Remora MUST provide a manifest-driven pipeline runner that executes supported radar/external-analysis stages from an explicit pipeline manifest after linting each stage immediately before execution, MUST support explicit resume behavior that skips already completed stages only when their deterministic report artifacts validate as fresh evidence for the current stage config, and MUST support read-only operator summaries of emitted run receipts.

#### Scenario: Lint-first successful execution [r[pipeline-run-manifest.scenario.success]]

- GIVEN a valid `remora.nickel-pipeline.v1` manifest with supported config exports and lint order
- WHEN an operator runs `remora pipeline run --manifest <manifest> --output <report>`
- THEN Remora MUST validate the manifest and lint each stage before executing that stage
- AND MUST execute the supported stages in manifest order using explicit config paths and deterministic state directories
- AND MUST write a bounded aggregate report containing per-stage receipts and zero diagnostics.

#### Scenario: Stage lint failure prevents that stage execution [r[pipeline-run-manifest.scenario.lint-failure]]

- GIVEN a manifest whose next stage config export fails lint
- WHEN an operator runs `remora pipeline run --manifest <manifest> --output <report>`
- THEN Remora MUST return a nonzero error before invoking that failing stage
- AND MUST write a bounded error report when an explicit output path is provided.

#### Scenario: Unsupported execution stage is rejected [r[pipeline-run-manifest.scenario.unsupported-stage]]

- GIVEN a manifest that names an unsupported stage kind or unsupported schema
- WHEN `pipeline run` parses the manifest
- THEN Remora MUST fail closed with a structured diagnostic rather than inferring or skipping stage behavior.

#### Scenario: Explicit resume skips completed stages [r[pipeline-run-manifest.scenario.resume-skip-completed]]

- GIVEN a valid `remora.nickel-pipeline.v1` manifest whose deterministic stage report artifacts already exist for one or more stages
- AND each existing report artifact parses as the expected stage report and is not older than that stage's config export
- WHEN an operator runs `remora pipeline run --resume --manifest <manifest> --output <report>`
- THEN Remora MUST validate the manifest and lint each stage before either skipping or executing that stage
- AND MUST skip any stage whose expected report artifact validates as fresh completed-stage evidence
- AND MUST record each skipped stage with `status: "skipped"`, the expected report path, and a bounded aggregate skipped-stage count.

#### Scenario: Resume remains explicit [r[pipeline-run-manifest.scenario.resume-explicit]]

- GIVEN a valid manifest whose deterministic stage report artifacts already exist
- WHEN an operator runs `remora pipeline run --manifest <manifest> --output <report>` without `--resume`
- THEN Remora MUST preserve normal execution semantics and MUST NOT skip stages solely because prior report artifacts exist.

#### Scenario: Resume re-executes stale or invalid completed evidence [r[pipeline-run-manifest.scenario.resume-invalid-evidence]]

- GIVEN a valid `remora.nickel-pipeline.v1` manifest whose expected stage report file exists
- AND the report is malformed, has the wrong report shape, or is older than that stage's config export
- WHEN an operator runs `remora pipeline run --resume --manifest <manifest> --output <report>`
- THEN Remora MUST NOT skip that stage solely because the file exists
- AND MUST execute the stage normally after that stage's lint passes.

#### Scenario: JUnit export [r[pipeline-run-manifest.scenario.junit-export]]

- GIVEN a valid exported pipeline manifest
- WHEN an operator runs `remora pipeline run --manifest <manifest> --junit-output <report.xml>`
- THEN Remora MUST execute the normal manifest-run path and write a bounded JUnit XML testsuite derived from the same pipeline run report
- AND the JUnit testsuite MUST include one testcase per pipeline stage with skipped stages represented as skipped testcases and non-ok/non-skipped stages represented as failures
- AND the JSON stdout or `--output` report MUST remain the authoritative structured receipt

#### Scenario: JUnit export on bounded error report [r[pipeline-run-manifest.scenario.junit-error-export]]

- GIVEN a manifest run fails after Remora has constructed a bounded pipeline run report
- WHEN `--junit-output <report.xml>` is present
- THEN Remora MUST write a JUnit XML testsuite representing the failed report before returning the original nonzero error

#### Scenario: Summarize emitted run receipt [r[pipeline-run-manifest.scenario.summarize-receipt]]

- GIVEN `pipeline run` has emitted an authoritative JSON run receipt
- WHEN an operator runs `remora pipeline summarize --input <report.json>`
- THEN Remora MUST derive the summary solely from that JSON receipt
- AND MUST NOT alter pipeline execution, lint, resume, JUnit export, or stage artifact semantics.

### Requirement: Pipeline run side-effect boundary [r[pipeline-run-boundary]]

The manifest-driven runner MUST NOT run Nickel exports, direct external tool adapters beyond existing stage commands, forge providers, repository mutations, or reasoning execute mode.

#### Scenario: Reasoning-capable stages remain dry-run [r[pipeline-run-boundary.scenario.reasoning-dry-run]]

- GIVEN a manifest with extraction, Tiger Style, or radar-correlation stages
- WHEN `pipeline run` executes those stages
- THEN Remora MUST pass dry-run reasoning controls to those stages
- AND MUST record report artifact paths without executing Hermes/Clankers reasoning calls.

### Requirement: Pipeline receipt summary [r[pipeline-summarize-receipts]]

Remora MUST provide a read-only pipeline receipt summary command that derives compact operator-facing summaries from bounded `pipeline run` JSON receipts without re-running pipeline stages.

#### Scenario: Text summary for a successful run [r[pipeline-summarize-receipts.scenario.text-success]]

- GIVEN a bounded `PipelineRunReport` JSON receipt with status `ok`
- WHEN an operator runs `remora pipeline summarize --input <report.json> --format text`
- THEN Remora MUST print a compact text summary containing the run status, manifest path, stage count, skipped-stage count, diagnostic count, and one bounded line per stage
- AND Remora MUST exit successfully without reading stage report artifacts or invoking pipeline execution.

#### Scenario: JSON summary for automation [r[pipeline-summarize-receipts.scenario.json-output]]

- GIVEN a bounded `PipelineRunReport` JSON receipt
- WHEN an operator runs `remora pipeline summarize --input <report.json> --format json --output <summary.json>`
- THEN Remora MUST write a bounded `pipeline summarize` JSON summary DTO to the explicit output path
- AND stdout MUST contain the same JSON summary when no output-only mode is requested.

#### Scenario: Failed run summary gates nonzero [r[pipeline-summarize-receipts.scenario.failed-run-nonzero]]

- GIVEN a bounded `PipelineRunReport` JSON receipt whose status is not `ok`
- WHEN an operator runs `remora pipeline summarize --input <report.json>`
- THEN Remora MUST emit the bounded summary before returning a nonzero error
- AND the summary MUST preserve aggregate status and failing stage status without embedding unbounded diagnostics.

### Requirement: Pipeline SARIF Diagnostic Export [r[pipeline-sarif-export]]

The system MUST provide a read-only pipeline SARIF export command that derives SARIF 2.1.0 output from authoritative Remora diagnostic JSON receipts.

#### Scenario: Export SARIF from a config lint receipt [r[pipeline-sarif-export.scenario.config-lint]]
- GIVEN a `config lint` JSON report containing structured diagnostics
- WHEN an operator runs `remora pipeline sarif --input <config-lint-report.json> --output <report.sarif>`
- THEN the command MUST write a SARIF 2.1.0 log containing one SARIF result per diagnostic and rule IDs derived from diagnostic codes

#### Scenario: Export SARIF from a pipeline lint receipt [r[pipeline-sarif-export.scenario.pipeline-lint]]
- GIVEN a `pipeline lint` JSON report containing aggregate or stage diagnostics
- WHEN an operator runs `remora pipeline sarif --input <pipeline-lint-report.json>`
- THEN the command MUST emit SARIF derived only from the report diagnostics without running stages or re-linting configs

#### Scenario: Export SARIF from a pipeline run receipt [r[pipeline-sarif-export.scenario.pipeline-run]]
- GIVEN a `pipeline run` JSON report containing failed-stage diagnostics
- WHEN an operator runs `remora pipeline sarif --input <pipeline-run-report.json>`
- THEN the command MUST emit bounded SARIF results for those diagnostics while preserving the run receipt as the source of truth

#### Scenario: Unsupported receipt fails closed [r[pipeline-sarif-export.scenario.unsupported]]
- GIVEN a JSON file that is not a supported Remora diagnostic receipt
- WHEN an operator runs `remora pipeline sarif --input <file.json>`
- THEN the command MUST fail closed and MUST NOT synthesize SARIF diagnostics from unsupported shapes

### Requirement: Dogfood review gate [r[hermes-orchestration.dogfood-review-gate]]
Remora MUST provide a deterministic dogfood review gate that surfaces high-risk reasoning, shell execution, artifact freshness, and operator UX findings before new automation slices are accepted.

#### Scenario: Known audit debt is explicit and bounded [r[hermes-orchestration.dogfood-review-gate.scenario.bounded-known-debt]]
- GIVEN the repository contains known dogfood review findings from prior manual audit
- WHEN the dogfood review gate runs
- THEN the report MUST list those findings by stable rule identifier
- AND the gate MUST fail when any rule exceeds its tracked maximum count

#### Scenario: Operator CLI UX is checked as a process [r[hermes-orchestration.dogfood-review-gate.scenario.process-cli-ux]]
- GIVEN the Remora binary is available from the build environment
- WHEN dogfood review runs CLI UX checks
- THEN top-level help, version, nested help, and unknown option behavior MUST be checked through the executable boundary instead of only private helper calls

### Requirement: Service Cron Deployment Loop [r[service-cron-deployment-loop]]
The system MUST provide an operator-documented cron or service loop that runs scheduled Remora workflows, writes stable status artifacts, and exposes alertable summaries without requiring log parsing.

#### Scenario: Cron loop uses stable artifacts [r[service-cron-deployment-loop.scenario.stable-artifacts]]
- GIVEN an operator configures a recurring Remora schedule
- WHEN the cron or service loop runs
- THEN it MUST write schedule report, rollup, index, last-status, and failure sidecar artifacts under a configured state directory

#### Scenario: Alert command is machine-readable [r[service-cron-deployment-loop.scenario.alert-command]]
- GIVEN a prior schedule run produced status artifacts
- WHEN an operator invokes the documented status or summarize command with fail-on selectors
- THEN Remora MUST return bounded JSON or text output and MUST use nonzero exit codes when selected alert conditions match

#### Scenario: Deployment example is dry-run safe [r[service-cron-deployment-loop.scenario.dry-run-safe-example]]
- GIVEN an operator copies the example deployment configuration
- WHEN it runs without provider credentials
- THEN Remora MUST avoid provider mutations, avoid credential lookup, and still produce local status evidence or a stable pre-run failure artifact

### Requirement: Conversational reasoning effects [r[hermes-orchestration.conversational-reasoning-effects]]

Remora MUST execute any reasoning used for interactive review chat, finishing-touch proposals, issue planning, walkthrough generation, or learned-preference suggestions through bounded neutral `Reasoning*` shell effects with explicit purpose, schema, context limits, and fail-closed response validation.

#### Scenario: Interaction reply reasoning is schema validated [r[hermes-orchestration.conversational-reasoning-effects.scenario.reply-schema]]

- GIVEN an interactive review event requires a natural-language reply
- WHEN Remora invokes a reasoning backend
- THEN the request MUST include a purpose-specific schema for reply body, cited source ids, confidence, and optional follow-up actions
- AND malformed, oversized, uncited, or unsupported action responses MUST be rejected before provider publication

#### Scenario: Finishing-touch reasoning cannot authorize apply [r[hermes-orchestration.conversational-reasoning-effects.scenario.no-apply-authority]]

- GIVEN a reasoning backend proposes a patch, unit test, docstring, simplification, or conflict resolution
- WHEN the shell validates the response
- THEN the accepted response MAY become a bounded proposal artifact
- AND it MUST NOT directly authorize workspace mutation, provider publication, comment resolution, approval, or merge

### Requirement: Product surfaces remain thin shells [r[hermes-orchestration.product-surfaces]]

Remora MAY expose IDE, chat, webhook, service, or plugin product surfaces, but each surface MUST be a thin shell around the same bounded CLI/service commands, core DTO validation, provider adapters, reasoning effects, and artifact writers used by non-interactive workflows.

#### Scenario: IDE review uses same review engine [r[hermes-orchestration.product-surfaces.scenario.ide-review]]

- GIVEN an IDE extension or local editor integration requests a review of a workspace diff
- WHEN Remora processes the request
- THEN the surface MUST lower the diff into the same bounded `CodeReviewInput` or local review input shape used by CLI review
- AND it MUST write or return bounded review artifacts without requiring provider credentials or forge publication

#### Scenario: Chat surface creates explicit interaction events [r[hermes-orchestration.product-surfaces.scenario.chat-events]]

- GIVEN a Slack, chat, or Hermes plugin surface receives a user command for a configured repository/change request
- WHEN Remora accepts the command
- THEN it MUST lower the command into the same neutral review interaction event model used by provider comments
- AND the surface MUST NOT bypass authorization, bounds, reasoning validation, or publication gates

#### Scenario: Hosted service does not own core policy [r[hermes-orchestration.product-surfaces.scenario.hosted-service-boundary]]

- GIVEN a future hosted service wraps Remora
- WHEN it schedules reviews, stores state, or receives webhooks
- THEN it MUST still persist bounded artifacts and pass validated DTOs into core/shell workflows
- AND hosted-service-specific storage, queueing, billing, or UI state MUST NOT become required by `remora-core`

### Requirement: Knowledge artifact orchestration [r[hermes-orchestration.knowledge-artifact-orchestration]]

Remora MUST provide scheduler- and review-friendly commands for linting, importing, proposing, and summarizing knowledge artifacts without relying on ambient global memory or unbounded chat transcripts.

#### Scenario: Knowledge lint is read-only [r[hermes-orchestration.knowledge-artifact-orchestration.scenario.lint-read-only]]

- GIVEN an operator supplies repository or organization knowledge artifact paths
- WHEN `remora knowledge lint` or equivalent validation runs
- THEN it MUST validate schema version, scope, selectors, provenance, freshness, size bounds, and unsupported instruction forms
- AND it MUST NOT mutate memory, skills, repositories, provider settings, or knowledge files unless an explicit apply command is introduced later

#### Scenario: Learning suggestion is report-only [r[hermes-orchestration.knowledge-artifact-orchestration.scenario.learning-report-only]]

- GIVEN interaction processing identifies a possible durable preference
- WHEN post-run review or interaction reporting completes
- THEN Remora MAY write a bounded learning suggestion artifact
- AND applying that suggestion MUST require an explicit reviewed update to a repo/org knowledge artifact

### Requirement: Analyzer catalog orchestration [r[hermes-orchestration.analyzer-catalog-orchestration]]

Remora MUST expose read-only config lint and report-first execution/import commands for analyzer catalog entries so broad linter/security integration remains auditable and bounded.

#### Scenario: Analyzer config lint avoids tool execution [r[hermes-orchestration.analyzer-catalog-orchestration.scenario.config-lint]]

- GIVEN an analyzer catalog config with one or more tool descriptors
- WHEN config lint runs
- THEN Remora MUST validate descriptor shape, bounds, command templates, output schemas, severity mappings, and declared mutation capability
- AND it MUST NOT execute analyzers, inspect repositories, invoke reasoning, or contact providers

#### Scenario: Analyzer run writes fixed artifacts [r[hermes-orchestration.analyzer-catalog-orchestration.scenario.fixed-artifacts]]

- GIVEN an analyzer catalog config, explicit repository root, and explicit state directory
- WHEN analyzer execution is enabled for supported tools
- THEN Remora MUST execute only configured bounded command templates and write fixed input, raw-reference, normalized findings, report, and dashboard artifacts
- AND downstream review workflows MUST consume only validated normalized artifacts rather than raw analyzer stdout or provider payloads

### Requirement: Issue workflow orchestration [r[hermes-orchestration.issue-workflow-orchestration]]

Remora MUST expose scheduler-friendly commands for issue draft generation, issue enrichment, issue planning, and optional guarded provider publication with fixed bounded artifacts.

#### Scenario: Issue workflow dry-run is token-free [r[hermes-orchestration.issue-workflow-orchestration.scenario.dry-run-token-free]]

- GIVEN explicit finding/review/analyzer inputs and issue policy
- WHEN issue workflow runs in dry-run mode
- THEN Remora MUST write issue draft, enrichment, or plan artifacts without reading provider tokens or performing provider mutation calls

#### Scenario: Issue publication is guarded [r[hermes-orchestration.issue-workflow-orchestration.scenario.publication-guarded]]

- GIVEN an issue draft artifact and provider issue publication config
- WHEN execute publication is requested
- THEN Remora MUST validate draft freshness, repository identity, provider issue capability, duplicate policy, credentials, and bounds before any provider call
- AND it MUST write bounded publication success or failure evidence

### Requirement: Pipeline manifest contract authority runtime validation [r[hermes-orchestration.pipeline-contract-authority-runtime]]

Remora MUST validate pipeline manifest contract-authority metadata at runtime for Nickel-authored pipeline manifests before executing or aggregating pipeline stages.

#### Scenario: Nickel-only authority is accepted [r[hermes-orchestration.pipeline-contract-authority-runtime.scenario.accept-nickel-only]]

- GIVEN a pipeline manifest exported from the Nickel pipeline template with `contract_authority.owner = "nickel"`
- AND `contract_authority.mode = "nickel-only"`
- AND `contract_authority` forbids parallel JSON Schema contract exports
- WHEN `remora pipeline lint` or `remora pipeline run` validates the manifest
- THEN Remora MUST accept the manifest authority and continue with the normal bounded config validation flow

#### Scenario: Contradictory authority fails before stage execution [r[hermes-orchestration.pipeline-contract-authority-runtime.scenario.reject-contradictory-authority]]

- GIVEN a pipeline manifest with a supported schema version but contract authority that is missing required Nickel-only fields, names a non-Nickel owner, uses a non-`nickel-only` mode, or permits JSON Schema as a parallel contract export
- WHEN `remora pipeline lint` or `remora pipeline run` validates the manifest
- THEN Remora MUST fail closed with a structured diagnostic identifying the invalid contract-authority field
- AND it MUST NOT execute stage lints, scanner adapters, report writers, provider calls, or reasoning commands

#### Scenario: Rust remains runtime validator [r[hermes-orchestration.pipeline-contract-authority-runtime.scenario.rust-runtime-validator]]

- GIVEN Nickel declares the external pipeline/dashboard-facing contract policy
- WHEN Rust receives the exported JSON manifest
- THEN Rust MUST validate the received manifest shape and authority before trusting paths, stages, or contract metadata
- AND Nickel MUST NOT be invoked from the deterministic core or used as the runtime validator for untrusted shell inputs

### Requirement: Pipeline contract discovery receipt [r[hermes-orchestration.pipeline-contract-discovery]]

Remora MUST provide a read-only pipeline contract discovery receipt that points operators and dashboards to the Nickel-authored pipeline manifest contract without creating a parallel contract format.

#### Scenario: Discovery emits bounded metadata [r[hermes-orchestration.pipeline-contract-discovery.scenario.bounded-metadata]]

- GIVEN an operator or dashboard invokes the pipeline contract discovery command
- WHEN Remora emits the discovery receipt
- THEN the receipt MUST include the command name, status, pipeline manifest schema version, Nickel template path, Nickel export command, contract-authority owner, contract-authority mode, and prohibited parallel export formats
- AND it MUST NOT include provider credentials, raw pipeline artifacts, generated stage reports, or an alternate JSON Schema contract

#### Scenario: Discovery matches Nickel manifest [r[hermes-orchestration.pipeline-contract-discovery.scenario.matches-nickel]]

- GIVEN the default Nickel pipeline template exports a manifest
- WHEN the pipeline contract discovery check runs
- THEN the CLI discovery receipt MUST match the exported manifest's schema version and contract-authority fields
- AND drift between the CLI receipt and Nickel manifest MUST fail a deterministic script or Nix check

#### Scenario: Discovery is read-only [r[hermes-orchestration.pipeline-contract-discovery.scenario.read-only]]

- GIVEN a discovery command invocation
- WHEN the command runs
- THEN it MUST NOT execute pipeline stages, read generated stage artifacts, invoke scanners, mutate repositories, contact providers, or require credentials

### Requirement: Nickel pipeline Nix check [r[hermes-orchestration.nickel-pipeline-nix-check]]

Remora MUST expose a local/CI Nix check that runs the Nickel pipeline generation and Rust handoff validation without credentials or live provider calls.

#### Scenario: Nix check validates pipeline generation [r[hermes-orchestration.nickel-pipeline-nix-check.scenario.validates-generation]]

- GIVEN the repository flake checks are evaluated for the supported system
- WHEN the Nickel pipeline check runs
- THEN it MUST typecheck the default Nickel pipeline, export the manifest and stage configs, run the bounded Rust pipeline validation flow, and fail on contract-authority drift
- AND it MUST complete without provider credentials, network-only provider calls, or mutable repository operations

#### Scenario: Check artifacts are inspectable [r[hermes-orchestration.nickel-pipeline-nix-check.scenario.inspectable-artifacts]]

- GIVEN the Nix check completes successfully
- WHEN an operator inspects the check output
- THEN the generated manifest, stage configs, run receipt, summary, SARIF, resume report, and aggregate lint report SHOULD be available or reproducible from the documented script invocation

#### Scenario: Remote builder fallback is non-authoritative [r[hermes-orchestration.nickel-pipeline-nix-check.scenario.remote-builder-fallback]]

- GIVEN an optional remote builder is unavailable but Nix can build locally
- WHEN the Nickel pipeline Nix check exits successfully locally
- THEN Remora documentation and reporting MAY treat the remote builder warning as non-fatal
- AND the check MUST still fail on local script, Nickel, or Rust validation failures

### Requirement: Operator config contract authority [r[hermes-orchestration.operator-config-contract-authority]]

Remora MUST make the contract authority for Nickel-authored operator configuration explicit while preserving Rust fail-closed validation for runtime use.

#### Scenario: Operator config declares Nickel authority [r[hermes-orchestration.operator-config-contract-authority.scenario.declares-authority]]

- GIVEN an operator exports the default Nickel configuration or an operator contract manifest
- WHEN the exported artifact is inspected
- THEN it MUST declare Nickel as the owner of mergeable operator policy contracts
- AND it MUST declare a Nickel-only mode that forbids parallel JSON Schema contract exports unless a future OpenSpec explicitly changes that policy

#### Scenario: Runtime config validation remains Rust-owned [r[hermes-orchestration.operator-config-contract-authority.scenario.rust-validation]]

- GIVEN Rust receives exported operator configuration JSON
- WHEN `remora config`, `config lint`, scheduled review, orchestration, publication, or reasoning commands validate it
- THEN Rust MUST continue to validate bounds, provider settings, token environment names, reasoning profiles, schedule limits, and side-effect gates fail-closed
- AND Nickel authority metadata MUST NOT replace runtime DTO validation

#### Scenario: Invalid operator authority fails deterministically [r[hermes-orchestration.operator-config-contract-authority.scenario.invalid-authority]]

- GIVEN an exported operator config or contract manifest has missing, contradictory, or non-Nickel contract-authority metadata
- WHEN the relevant config validation or contract check runs
- THEN Remora MUST fail with a structured diagnostic before provider token lookup, provider calls, reasoning execution, or repository mutation

### Requirement: Dashboard contract chain dogfood [r[hermes-orchestration.dashboard-contract-chain-dogfood]]

Remora MUST provide a token-free dogfood check that exercises the dashboard-facing contract chain across review-product and pipeline contract surfaces and emits bounded evidence for operator inspection.

#### Scenario: Dogfood joins review-product and pipeline contract evidence [r[hermes-orchestration.dashboard-contract-chain-dogfood.scenario.joins-evidence]]

- GIVEN the saved Remora review-product dashboard discovery fixture and the default Nickel pipeline manifest
- WHEN the dashboard contract chain dogfood check runs
- THEN it SHOULD validate review-product template discovery, review-product summary health, dashboard discovery fixture expectations, pipeline Nickel contract authority, and pipeline manifest/runtime validation in one bounded flow
- AND it SHOULD write a receipt listing the checked artifact paths, schema versions, authority modes, and status counts

#### Scenario: Dogfood is credential-free and non-mutating [r[hermes-orchestration.dashboard-contract-chain-dogfood.scenario.credential-free]]

- GIVEN the dogfood check runs in a local dev shell or Nix check
- WHEN it executes the contract chain
- THEN it MUST NOT require provider credentials, contact live forge providers, mutate repositories, publish comments, or invoke unbounded reasoning
- AND all inputs MUST be explicit saved fixtures, Nickel templates, or generated local artifacts under an explicit output directory

#### Scenario: Chain drift fails with bounded diagnostics [r[hermes-orchestration.dashboard-contract-chain-dogfood.scenario.drift-fails]]

- GIVEN review-product or pipeline contract metadata drifts from the Nickel-authored authority
- WHEN the dogfood check compares the generated receipts and manifests
- THEN it MUST fail with a bounded diagnostic identifying the mismatched role, schema version, path, or authority field
- AND operators MUST NOT need to parse full artifact bodies to locate the failing contract surface

### Requirement: Dashboard contract discovery [r[hermes-orchestration.dashboard-contract-discovery]]

Remora MUST expose a bounded discovery surface for dashboard-facing artifact contracts that are not already covered by review-product, pipeline, or operator config manifests, and the external contract authority for that surface MUST be Nickel-only.

#### Scenario: Dashboard contracts are discoverable [r[hermes-orchestration.dashboard-contract-discovery.scenario.discovery-receipt]]

- GIVEN a checkout containing the dashboard contract Nickel manifest
- WHEN an operator runs `remora dashboard contracts`
- THEN Remora MUST emit a bounded JSON receipt naming the Nickel manifest path, Nickel export command, manifest field, dashboard contract count, and Nickel-only `contract_authority`
- AND the receipt MUST NOT expose or reference a JSON Schema contract export.

#### Scenario: Dashboard contract check rejects parallel schema exports [r[hermes-orchestration.dashboard-contract-discovery.scenario.no-parallel-json-schema]]

- GIVEN the repository contains dashboard-facing contract declarations
- WHEN the dashboard contract check runs
- THEN it MUST typecheck/export the Nickel dashboard manifest, compare the CLI discovery receipt against the manifest authority and count, and fail if dashboard JSON Schema contract files are present.

### Requirement: Dashboard contract source coverage audit [r[hermes-orchestration.dashboard-contract-source-coverage]]

The system MUST provide an automated repo-wide source audit that fails when dashboard-facing artifact paths or schema-version literals are not covered by the Nickel dashboard contract manifest or an explicit non-dashboard exclusion.

#### Scenario: Dashboard contract literals are covered by Nickel

- GIVEN the repository contains Rust source literals for dashboard-facing artifact paths and schema versions
- WHEN the dashboard contract check runs
- THEN the check exports the Nickel dashboard contract manifest
- AND compares the manifest against the discovered dashboard-facing literals
- AND fails closed if a discovered dashboard-facing literal is not covered by Nickel

### Requirement: Bounded reasoning fallback profiles [r[hermes-orchestration.reasoning-fallback-profiles]]

Remora MUST support bounded operator-configured reasoning fallback profiles while preserving deterministic request validation, bounded command execution, fail-closed output validation, and operator-visible attempt/result evidence for primary and fallback reasoning routes.

#### Scenario: Primary model remains explicit [r[hermes-orchestration.reasoning-fallback-profiles.scenario.primary-explicit]]

- GIVEN an operator config declares a primary reasoning CLI, provider, and model
- WHEN Remora builds a reasoning command
- THEN it MUST attempt that primary config before any configured fallback
- AND it MUST preserve the same bounded typed-response validation for primary and fallback outputs

#### Scenario: Qwen Aspen2 fallback is isolated [r[hermes-orchestration.reasoning-fallback-profiles.scenario.qwen-isolated]]

- GIVEN `reasoning.fallbacks` includes `qwen36-local`
- WHEN the primary reasoning command fails and Remora attempts the fallback
- THEN it MUST invoke Clankers with model `user.Qwen3.6-35B-A3B`
- AND it MUST use an isolated HOME so existing Codex or Anthropic credentials are not implicitly reused
- AND it MUST fail closed for unknown fallback profile names

#### Scenario: Nickel configs declare default and fallback [r[hermes-orchestration.reasoning-fallback-profiles.scenario.nickel-configs]]

- GIVEN the default or live review-schedule Nickel configs are exported
- WHEN the exported JSON is inspected or linted
- THEN the primary reasoning model MUST be `openai-codex/gpt-5.3-codex`
- AND the configured fallback list MUST include `qwen36-local`.

#### Scenario: Schedule artifacts expose selected reasoning config [r[hermes-orchestration.reasoning-fallback-profiles.scenario.schedule-artifact-selection]]

- GIVEN `review-schedule` plans or executes a scheduled review item
- WHEN it writes the schedule report and per-item schedule artifact
- THEN each run entry MUST include the selected reasoning CLI, model, provider, and fallback profile list so operators can audit primary and fallback routing without parsing source config.

#### Scenario: Reasoning reports record primary and fallback attempts [r[hermes-orchestration.reasoning-fallback-profiles.scenario.attempt-evidence]]

- GIVEN reasoning execution has a primary route and zero or more configured fallback profiles
- WHEN Remora writes the reasoning execution report for dry-run or execute mode
- THEN the report MUST include a bounded ordered attempt list with each attempt role (`primary` or `fallback`), profile identifier when applicable, CLI, provider, model, status, and stable failure code when an attempt fails
- AND the report MUST identify the accepted attempt when a typed response is accepted
- AND the report MUST NOT include prompts, provider credentials, raw provider payloads, unbounded stdout, or unbounded stderr in attempt evidence

#### Scenario: Fallback success is auditable from schedule artifacts [r[hermes-orchestration.reasoning-fallback-profiles.scenario.schedule-fallback-result]]

- GIVEN `review-schedule` executes a scheduled review item whose primary reasoning attempt fails and a fallback attempt succeeds
- WHEN it writes the schedule report, rollup/dashboard inputs, and per-run artifacts
- THEN the schedule-visible run evidence MUST distinguish configured fallbacks from attempted fallbacks
- AND it MUST include the accepted reasoning route and bounded attempt status counts or references so cron dashboards can report fallback usage without parsing logs

#### Scenario: All fallback attempts fail closed with evidence [r[hermes-orchestration.reasoning-fallback-profiles.scenario.all-fallbacks-fail]]

- GIVEN a primary reasoning attempt fails and every configured fallback attempt also fails or returns an invalid typed response
- WHEN Remora records the failed review item
- THEN it MUST fail the reasoning stage without publishing comments or mutating repositories
- AND it MUST write bounded attempt evidence with stable failure codes for the primary and fallback attempts
- AND schedule summary/status commands MUST preserve the item failure without requiring operators to inspect raw logs

### Requirement: Schedule receipts expose reasoning profile routing [r[hermes-orchestration.reasoning-profile-receipts]]

`review-schedule` rollup, summarize, and status receipts MUST expose bounded aggregate reasoning profile evidence so operators can audit primary/fallback routing without opening raw per-run artifacts.

#### Scenario: Configured profile routes are visible

- GIVEN a schedule run selects a named primary reasoning profile and configured fallback profile list
- WHEN Remora writes rollup, summarize, or status JSON receipts
- THEN the receipt MUST include bounded counts for selected primary profiles and configured fallback profiles
- AND profile identifiers MUST be stable operator config identifiers or a neutral inline-route label when no named profile is configured

#### Scenario: Accepted and failed attempt profiles are visible

- GIVEN reasoning execution records bounded attempt evidence for primary and fallback attempts
- WHEN Remora writes rollup, summarize, or status JSON receipts
- THEN the receipt MUST include bounded counts for accepted attempt profiles
- AND it MUST include bounded counts for failed attempted profiles with stable profile identifiers
- AND it MUST NOT include prompts, provider credentials, raw provider payloads, unbounded stdout, or unbounded stderr
