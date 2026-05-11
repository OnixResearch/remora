# hermes-orchestration Specification

## Purpose
TBD - created by archiving change define-hermes-changebot-architecture. Update Purpose after archive.
## Requirements
### Requirement: CLI-Service First Integration [r[hermes-orchestration.cli-service-first]]

`changebot` SHALL expose CLI/service commands that can run without a Hermes plugin. Hermes cron and external schedulers SHALL be able to invoke those commands directly.

#### Scenario: Cron invokes scan [r[hermes-orchestration.cli-service-first.scenario.cron-scan]]

- GIVEN a configured repository set and schedule
- WHEN Hermes cron invokes `changebot scan` or an equivalent command
- THEN the command produces a bounded report of planned, applied, skipped, and escalated updates
- AND it does not require an installed Hermes plugin

### Requirement: Hermes Skill Policy [r[hermes-orchestration.skill-policy]]

The system MUST support a Hermes skill or project policy artifact that describes operator preferences, grouping rules, review tone, verification commands, and escalation criteria.

#### Scenario: Skill guides human-facing review [r[hermes-orchestration.skill-policy.scenario.review-guidance]]

- GIVEN the shell asks Hermes to draft a change-request description
- WHEN a changebot operator skill is loaded
- THEN the prompt includes update policy, verification expectations, and review tone
- AND the generated description is validated before publication

### Requirement: Hermes Calls as Validated Effects [r[hermes-orchestration.validated-effects]]
Hermes interactions MUST be represented as shell-executed effects with bounded inputs, typed request/response schemas, and fail-closed validation before results influence planning; the shell MUST be configurable through explicit operator reasoning CLI defaults that select bounded command templates, while command-line overrides MUST take precedence for one-off runs. Scheduled review repositories MUST be able to provide a complete per-repository reasoning override that replaces the top-level default only for that repository's scheduled items. The shell MUST support both Hermes-compatible and Clankers-compatible one-shot profiles behind Cargo feature gates, default to the Clankers-compatible profile when default features are enabled, reject configured profiles whose Cargo feature is disabled before spawning a process, and avoid embedding unbounded shell snippets or bypassing typed JSON validation. Effectful external reasoning execution MUST be exposed through neutral shell/client interfaces that are not named for a single CLI provider while preserving the existing core request/response compatibility contracts.

#### Scenario: Configured Clankers reasoning for scheduled runs [r[hermes-orchestration.validated-effects.configured-clankers]]
- GIVEN an exported operator config with reasoning CLI profile `clankers` and binary `./clankers`
- WHEN a scheduled review run executes saved model reasoning effects without explicit CLI override flags
- THEN Changebot MUST use the configured Clankers-compatible command template and still validate request bounds and typed JSON responses before accepting the result

#### Scenario: Command-line override precedence [r[hermes-orchestration.validated-effects.cli-override]]
- GIVEN operator config defaults select one supported reasoning CLI profile
- WHEN an operator passes explicit reasoning CLI flags for a run
- THEN the explicit flags MUST override the config defaults for that run without mutating the saved operator config

#### Scenario: Repository-specific override selects alternate profile [r[hermes-orchestration.validated-effects.repository-override]]
- GIVEN a top-level reasoning config using Clankers
- AND a scheduled repository config with a complete reasoning override using another enabled reasoning CLI profile and explicit binary
- WHEN `review-schedule` prepares that repository's review item
- THEN the item MUST use the override command template and binary for its reasoning stage
- AND other scheduled repositories without overrides MUST continue to inherit the top-level Clankers config

#### Scenario: Invalid repository override fails before side effects [r[hermes-orchestration.validated-effects.invalid-repository-override]]
- GIVEN a scheduled repository config with an unsupported reasoning CLI profile
- WHEN operator config is validated
- THEN validation MUST fail before provider token lookup, provider calls, or reasoning process execution

#### Scenario: Neutral shell seam selects provider profile [r[hermes-orchestration.validated-effects.neutral-shell-seam]]
- GIVEN a configured reasoning CLI profile for Hermes or Clankers
- WHEN the shell builds and executes a reasoning request
- THEN the implementation uses neutral `Reasoning*` shell/client/config/runner abstractions instead of provider-specific `Hermes*` shell abstractions
- AND the selected command template still determines the provider-specific argv shape
- AND existing serialized request/report compatibility is preserved

### Requirement: Nickel Operator Policy [r[hermes-orchestration.nickel-policy]]

The system MUST support repo-local Nickel policy for external operator configuration while preserving Rust validation for core invariants and untrusted Hermes outputs; Nickel-authored human fixture policy MUST be freshness-checked against generated JSON before shell execution.

#### Scenario: Nickel-authored dogfood fixture exports runtime policy [r[hermes-orchestration.nickel-policy.scenario.dogfood-fixture-export]]

- GIVEN a Nickel-authored dogfood review-schedule fixture with explicit fixture contracts and defaults
- WHEN the fixture is exported to JSON
- THEN the exported JSON MUST be byte-for-byte freshness checked against the checked-in dogfood fixture or the check MUST fail with a bounded diff
- AND the exported JSON MUST still pass Rust `config lint` before being used by scheduler or operator-stint dogfood commands

#### Scenario: Dogfood fixture contracts do not enter deterministic core [r[hermes-orchestration.nickel-policy.scenario.dogfood-fixture-core-boundary]]

- GIVEN Nickel contracts validate human-authored dogfood fixture policy
- WHEN `review-schedule` or `operator-stint` consumes the exported JSON
- THEN Nickel MUST remain outside `changebot-core` and the runtime path MUST use Rust-owned bounded DTO validation before effects are planned or shell-side commands run
- AND Nickel MUST NOT validate untrusted reasoning responses, cryptographic material, provider tokens, raw provider payloads, or hot-path deterministic core invariants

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

Changebot MUST provide a scheduler-friendly CLI orchestration command that writes bounded JSON artifacts for each completed stage under an explicit operator-provided state directory, including Hermes request and response artifacts when a generated plan contains Hermes reasoning effects.

#### Scenario: Cron dry-run persists plan and apply artifacts [r[hermes-orchestration.persisted-stage-reports.scenario.cron-dry-run]]

- GIVEN an explicit plan input JSON file, operator config JSON file, repository root, and state directory
- WHEN Hermes cron invokes the orchestration command in dry-run mode
- THEN Changebot writes a plan artifact, an apply dry-run report artifact, and a final orchestration manifest artifact
- AND the manifest lists the generated artifact paths without requiring stdout scraping from intermediate commands

#### Scenario: Hermes request artifacts are fixed and bounded [r[hermes-orchestration.persisted-stage-reports.scenario.hermes-request-artifacts]]

- GIVEN a generated plan contains one or more `AskHermes` effects
- WHEN orchestration writes stage artifacts
- THEN Changebot MUST persist a fixed `hermes-requests.json` artifact containing only bounded serialized Hermes requests
- AND the final orchestration manifest MUST list the artifact path without requiring stdout scraping

#### Scenario: Optional Hermes reasoning stage preserves explicit side-effect gates [r[hermes-orchestration.persisted-stage-reports.scenario.hermes-stage-gates]]

- GIVEN orchestration is asked to run a Hermes stage
- WHEN `--hermes-dry-run` is supplied
- THEN Changebot MUST validate every extracted request and persist a `hermes-report.json` artifact without invoking Hermes
- WHEN `--hermes-execute` is supplied
- THEN Changebot MUST invoke the bounded Hermes shell client for each extracted request and persist only validated typed responses
- AND Changebot MUST reject invocations that request both Hermes modes

#### Scenario: Optional publish stage preserves guarded evidence gates [r[hermes-orchestration.persisted-stage-reports.scenario.publish-gates]]

- GIVEN orchestration is asked to publish after apply
- WHEN the apply stage did not produce a guarded execution report acceptable to the provider
- THEN Changebot MUST fail closed using the same publication validation rules as `changebot publish`
- AND it MUST NOT resolve provider tokens or call forge providers before those rules pass

#### Scenario: No ambient scheduler defaults [r[hermes-orchestration.persisted-stage-reports.scenario.no-ambient-defaults]]

- GIVEN a cron invocation omits the state directory or required input paths
- WHEN the orchestration command starts
- THEN Changebot MUST reject the invocation before running mutable stages
- AND it MUST NOT infer repository remotes, provider tokens, or output locations from ambient environment state

### Requirement: Extraction radar reasoning [r[hermes-orchestration.extraction-radar-reasoning]]

Changebot MUST support optional validated neutral-reasoning classification for bounded extraction-radar candidates while preserving deterministic filtering/ranking before any reasoning call and fail-closed response validation after the call.

#### Scenario: Reasoning request is bounded [r[hermes-orchestration.extraction-radar-reasoning.bounded-request]]

- GIVEN extraction radar has ranked candidates and policy enables reasoning for at most a configured candidate limit
- WHEN Changebot prepares reasoning requests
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
- THEN Changebot MUST still be able to write deterministic non-reasoned candidate/report/dashboard artifacts
- AND if reasoning was requested but failed validation, the report MUST record a structured reasoning diagnostic without mutating repositories or publishing forge comments

#### Scenario: Reasoning artifacts are fixed [r[hermes-orchestration.extraction-radar-reasoning.artifacts]]

- GIVEN extraction radar prepares or executes reasoning requests
- WHEN the run writes artifacts
- THEN Changebot MUST persist `extraction-reasoning-requests.json` and, when applicable, `extraction-reasoning-report.json` under the explicit state directory
- AND the final extraction report and dashboard MUST reference those source artifact paths rather than requiring stdout scraping

### Requirement: Tiger Style quality reasoning [r[hermes-orchestration.tigerstyle-quality-reasoning]]

Changebot MUST treat any reasoning over Tiger Style quality findings as an optional shell-executed validated effect over bounded summaries, not as a replacement for deterministic finding validation, aggregation, or operator policy enforcement.

#### Scenario: Reasoning receives bounded quality summaries [r[hermes-orchestration.tigerstyle-quality-reasoning.scenario.bounded-input]]

- GIVEN Tiger Style quality radar has produced validated findings and summaries
- WHEN policy enables optional reasoning classification
- THEN the reasoning request MUST include only bounded finding metadata, aggregate counts, selected rationale fields, and explicit classification schema
- AND it MUST NOT include raw stdout, raw stderr, raw source files, credentials, environment variables, or unbounded snippets

#### Scenario: Malformed reasoning response fails closed [r[hermes-orchestration.tigerstyle-quality-reasoning.scenario.fail-closed-response]]

- GIVEN a reasoning backend returns a malformed, oversized, unsupported, or schema-invalid classification response
- WHEN the shell validates the response
- THEN Changebot MUST reject the response and preserve the deterministic Tiger Style report
- AND it MUST NOT publish comments, change gate status, apply fixes, or mutate source based on the invalid response

#### Scenario: Reasoning classification remains advisory [r[hermes-orchestration.tigerstyle-quality-reasoning.scenario.advisory-classification]]

- GIVEN deterministic Tiger Style findings have configured gate or alert thresholds
- WHEN optional reasoning classifies findings as remediation-priority, human-review-required, likely-false-positive, extraction-related, or keep-separate
- THEN the report MAY include the bounded validated classifications
- AND gate/fail status MUST still be derived from explicit operator policy and deterministic findings unless a later OpenSpec adds a stricter policy

### Requirement: Radar correlation reasoning [r[hermes-orchestration.radar-correlation-reasoning]]

Changebot MUST treat any reasoning over radar-correlation results as an optional shell-executed validated effect over bounded summaries, not as a replacement for deterministic overlap computation, quality-weighted ranking, or operator policy enforcement.

#### Scenario: Reasoning receives bounded correlated summaries [r[hermes-orchestration.radar-correlation-reasoning.scenario.bounded-input]]

- GIVEN radar correlation has produced deterministic prioritized candidates and policy enables reasoning for at most a configured candidate limit
- WHEN Changebot prepares advisory reasoning requests
- THEN each request MUST include only bounded candidate metadata, repository/file/span summaries, score components, lint/group/severity counts, overlap reason codes, source artifact references, and an explicit classification schema
- AND it MUST NOT include raw source files, raw scanner payloads, raw stdout, raw stderr, credentials, environment variables, unbounded snippets, or ambient absolute paths

#### Scenario: Malformed reasoning response fails closed [r[hermes-orchestration.radar-correlation-reasoning.scenario.fail-closed-response]]

- GIVEN a reasoning backend returns a malformed, oversized, unsupported, or schema-invalid radar-correlation classification response
- WHEN the shell validates the response
- THEN Changebot MUST reject the response and preserve the deterministic radar-correlation report
- AND it MUST NOT publish comments, change gate status, apply fixes, mutate source, or alter deterministic ranking based on the invalid response

#### Scenario: Reasoning artifacts are fixed [r[hermes-orchestration.radar-correlation-reasoning.scenario.fixed-artifacts]]

- GIVEN radar correlation prepares or executes reasoning requests
- WHEN the run writes artifacts
- THEN Changebot MUST persist `radar-correlation-reasoning-requests.json` and, when applicable, `radar-correlation-reasoning-report.json` under the explicit state directory
- AND the final radar-correlation report and dashboard MUST reference those source artifact paths rather than requiring stdout scraping

### Requirement: Operator stint artifacts [r[hermes-orchestration.operator-stint-artifacts]]

Changebot MUST support a shell-side operator stint workflow that writes bounded, scheduler-friendly artifacts describing the stint objective, selected workflow, repo context snapshot, active OpenSpec queue summary, budget state, stage receipts, and final status under an explicit operator-provided state directory.

#### Scenario: Autonomous stint writes resume packet [r[hermes-orchestration.operator-stint-artifacts.scenario.resume-packet]]

- GIVEN an operator starts an autonomous Changebot stint with an explicit repository root and state directory
- WHEN the stint records its initial context
- THEN Changebot MUST write a bounded `repo-resume.json` artifact containing branch/ref status, active OpenSpec names and task counts, configured verification commands or policy references, known latest dashboard pointers, and redacted environment metadata
- AND it MUST NOT require scraping chat transcripts or human prose summaries to resume the next run

#### Scenario: Budget threshold checkpoints instead of mutating [r[hermes-orchestration.operator-stint-artifacts.scenario.budget-checkpoint]]

- GIVEN a stint has reached a configured tool, time, context, or stage budget threshold
- WHEN a mutable stage would otherwise start
- THEN Changebot MUST write a checkpointed stint status with the blocked stage, current artifacts, and one recommended next action
- AND it MUST NOT execute new mutable repository, forge, or reasoning side effects unless an explicit resume invocation supplies the checkpoint state

#### Scenario: Operator status works before schedule exists [r[hermes-orchestration.operator-stint-artifacts.scenario.operator-status-without-schedule]]

- GIVEN `operator-stint` has written a valid `operator-stint.json` under an explicit operator state directory
- AND the requested review-schedule state directory has no schedule summary or pre-run-failure artifacts yet
- WHEN the operator runs `review-schedule status --operator-state-dir <operator-dir>`
- THEN Changebot MUST return a bounded operator-only status report instead of failing on the missing schedule summary
- AND fail-on selectors for operator receipt health MUST still produce a nonzero exit when matched

#### Scenario: Operator stint sample input is generated [r[hermes-orchestration.operator-stint-artifacts.scenario.sample-input]]

- GIVEN an operator needs to start a fresh stint without hand-authoring the full `OperatorStint` JSON shape
- WHEN the operator runs `operator-stint sample` with explicit repository or output overrides
- THEN Changebot MUST emit a bounded valid `OperatorStint` JSON document that the existing `operator-stint --input` path accepts
- AND the sample path MUST NOT discover provider credentials, tokens, remotes, or mutable output locations from ambient environment state

### Requirement: Policy maintenance suggestions [r[hermes-orchestration.policy-maintenance-suggestions]]

Changebot MUST treat post-run policy, documentation, memory, and skill maintenance as bounded operator-visible suggestions unless a later explicit side-effect gate authorizes applying them.

#### Scenario: Skill suggestion is report-only [r[hermes-orchestration.policy-maintenance-suggestions.scenario.report-only]]

- GIVEN a stint encounters a reusable command, pitfall, or project convention
- WHEN post-run review is written
- THEN Changebot MAY include a bounded skill or policy suggestion with rationale, target scope, and supporting receipt paths
- AND it MUST NOT mutate global Hermes memory, global skills, or repo policy files without a separate explicit apply command or operator-reviewed patch

### Requirement: External analysis adapter orchestration [r[hermes-orchestration.external-analysis-adapter-orchestration]]

Changebot MUST expose scheduler-friendly shell/CLI orchestration for importing configured external analysis tool artifacts under explicit input and state paths, producing bounded reports without stdout scraping or ambient checkout discovery.

#### Scenario: Import writes fixed artifacts [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.fixed-artifacts]]

- GIVEN an operator supplies an explicit external analysis config, one or more input artifact paths, and a state directory
- WHEN Changebot imports external analysis observations
- THEN it MUST write a fixed external-analysis import report artifact under the state directory
- AND the report MUST include accepted, rejected, truncated, unsupported, and diagnostic counts plus source artifact references
- AND the command MUST NOT infer tool paths, repository roots, credentials, or output locations from ambient environment state

#### Scenario: Vericoder fixture import is report-only [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.vericoder-fixture-report-only]]

- GIVEN an operator supplies a Vericoder-style fixture artifact containing bounded proof, trajectory, oracle, span, digest, and provenance evidence
- WHEN Changebot imports the artifact in dry-run or fixture mode
- THEN the command MUST validate and persist normalized report-only observations
- AND it MUST NOT invoke Vericoder, mutate repositories, publish forge comments, mark gates passed, or require credentials

#### Scenario: Optional tool execution preserves adapter bounds [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.optional-tool-execution]]

- GIVEN a later implementation enables explicit execution for a supported external analysis tool profile
- WHEN the operator requests execution
- THEN Changebot MUST execute only a bounded, configured command template for that profile
- AND it MUST accept only validated normalized artifacts from the tool output path before writing reports or passing observations to core workflows
- AND malformed, oversized, missing, or schema-invalid tool output MUST fail closed with a structured diagnostic artifact

#### Scenario: Radar correlation accepts import report handoff [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.radar-accepts-import-report-handoff]]

- GIVEN an operator has run `changebot external-analysis` and has an `external-analysis-report.json` summary whose bounded input lists normalized `changebot.external-analysis.v1` artifact paths
- WHEN the operator configures `radar-correlate` `external_analysis` with the summary report path
- THEN Changebot MUST resolve the listed normalized artifact paths and validate those artifacts before correlation
- AND direct normalized external-analysis artifact paths MUST continue to work
- AND malformed summaries, missing referenced artifacts, oversized referenced artifacts, or unsupported referenced artifact schemas MUST fail closed without granting mutation, publication, or gate authority

#### Scenario: Captured Vericoder trajectory wrapper [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.captured-vericoder-wrapper]]

- GIVEN an operator has an explicit captured Vericoder trajectory record with schema `vericoder.trajectory-record.v1`
- AND the operator supplies bounded Changebot correlation metadata including repository id and trajectory digest
- WHEN the operator runs the Vericoder wrapper helper
- THEN Changebot MUST write a validated `changebot.external-analysis.v1` artifact containing Vericoder provenance, source artifact refs, proof trajectory/oracle observation evidence, and no-mutation evidence
- AND the helper MUST NOT invoke Vericoder, inspect ambient repository state, mutate repositories, publish forge comments, create branches, mark gates passed, or require credentials
- AND malformed records, unsupported schemas, missing required span/proof fields, oversized inputs, or invalid generated artifacts MUST fail closed before downstream import or correlation

#### Scenario: Radar demo exercises captured Vericoder wrapper [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.radar-demo-vericoder-wrapper]]

- GIVEN an operator requests a radar demo fixture with Vericoder-wrapper external evidence
- WHEN Changebot writes or runs the fixture
- THEN it MUST create an explicit captured `vericoder.trajectory-record.v1` fixture, wrapper output path, wrapper report path, and downstream external-analysis/radar configs
- AND `--run` MUST execute the wrapper helper before importing external-analysis artifacts and correlating radar evidence
- AND the demo MUST NOT invoke Vericoder, inspect ambient repositories, mutate repositories, publish forge comments, create branches, mark gates passed, or require credentials

### Requirement: External analysis correlation readiness [r[hermes-orchestration.external-analysis-correlation-readiness]]

Changebot MUST make external analysis observations available to deterministic radar/report correlation through stable artifact ids, normalized spans, selected-text digests, repository refs, and bounded reason codes.

#### Scenario: Correlation uses normalized evidence keys [r[hermes-orchestration.external-analysis-correlation-readiness.scenario.normalized-keys]]

- GIVEN extraction-radar candidates, Tiger Style findings, and external-analysis observations share repository refs, normalized paths/spans, selected-text digests, or source artifact ids
- WHEN Changebot computes report/dashboard correlation
- THEN it MUST join observations only through validated normalized keys and bounded evidence references
- AND it MUST NOT inspect raw source files, raw scanner payloads, or raw tool stdout during correlation

#### Scenario: External evidence remains advisory [r[hermes-orchestration.external-analysis-correlation-readiness.scenario.advisory-evidence]]

- GIVEN external analysis observations correlate with extraction or quality findings
- WHEN Changebot writes prioritized reports or optional reasoning requests
- THEN the report MAY include bounded external evidence summaries and source artifact references
- AND deterministic ranking, gate status, publication, or mutation behavior MUST remain governed by explicit Changebot policy unless a later OpenSpec changes that authority

### Requirement: Radar correlation sample config [r[hermes-orchestration.radar-correlation-sample-config]]

Changebot MUST provide a scheduler-friendly `radar-correlate sample` command that emits a bounded example radar correlation config from explicit operator-supplied artifact paths.

#### Scenario: Sample writes usable config [r[hermes-orchestration.radar-correlation-sample-config.scenario.usable-config]]

- GIVEN an operator supplies an extraction candidates path, Tiger Style repository id/path, and optionally an external-analysis artifact or import report path
- WHEN the operator runs `changebot radar-correlate sample` with stdout or `--output` mode
- THEN Changebot MUST emit JSON accepted by `changebot radar-correlate --config`
- AND the sample MUST NOT read artifacts, infer repository roots, invoke tools, mutate source files, or require credentials

### Requirement: Tiger Style radar sample config [r[hermes-orchestration.tigerstyle-radar-sample-config]]

Changebot MUST provide a scheduler-friendly `tigerstyle-radar sample` command that emits a bounded valid Tiger Style radar config from explicit operator-supplied paths and policy options.

#### Scenario: Sample emits accepted config [r[hermes-orchestration.tigerstyle-radar-sample-config.scenario.accepted-config]]

- GIVEN an operator supplies an explicit repository root and optionally a fixture path, tool version, profile, thresholds, and output path
- WHEN the operator runs `changebot tigerstyle-radar sample` in stdout or `--output` mode
- THEN Changebot MUST emit JSON accepted by `changebot tigerstyle-radar --config`
- AND the generated config MUST use canonical Tiger Style policy field names and serde enum values
- AND the sample command MUST NOT read repositories or fixtures, invoke Tiger Style, infer remotes, inspect credentials, mutate files outside `--output`, or require network access

### Requirement: Radar config lint [r[hermes-orchestration.radar-config-lint]]

Changebot MUST expose a read-only config lint command for radar pipeline configuration JSON so operators can validate existing configs, their explicit artifact handoffs, and bounded machine-readable diagnostics before running effectful pipeline stages.

#### Scenario: Valid radar pipeline configs pass lint [r[hermes-orchestration.radar-config-lint.scenario.valid-configs]]

- GIVEN explicit config files for extraction-radar, Tiger Style radar, external-analysis import, and radar correlation
- AND any artifact paths referenced by those configs point at the expected bounded artifact kind or supported captured input shape
- WHEN the operator runs `changebot config lint --kind <kind> --input <config.json>` for each supported kind
- THEN Changebot MUST deserialize and validate the config using the corresponding runtime bounds and policy validation
- AND it MUST read only the explicit artifact paths named by the selected config to validate path existence, size bounds, and artifact kind/schema compatibility
- AND it MUST return a bounded JSON report containing the command, kind, input path, status, diagnostic count, and structured diagnostic array
- AND it MUST NOT run scanners, Tiger Style, external analysis tools, reasoning backends, radar correlation, provider calls, or repository mutations

#### Scenario: Stale Tiger Style policy fails closed [r[hermes-orchestration.radar-config-lint.scenario.stale-tigerstyle-policy]]

- GIVEN a Tiger Style radar config that uses stale policy fields or unsupported profile casing
- WHEN the operator runs `changebot config lint --kind tigerstyle-radar --input <config.json>`
- THEN Changebot MUST fail closed before running Tiger Style or reading repository contents
- AND the diagnostic MUST identify the invalid config field through the existing typed validation error path

#### Scenario: Artifact kind mismatch fails closed [r[hermes-orchestration.radar-config-lint.scenario.artifact-kind-mismatch]]

- GIVEN a syntactically valid radar pipeline config whose explicit artifact path points at the wrong handoff kind, an unsupported schema, a missing file, or an import report that references invalid normalized artifacts
- WHEN the operator runs `changebot config lint --kind <kind> --input <config.json> --output <report.json>`
- THEN Changebot MUST fail closed through a bounded typed validation error before running any pipeline stage
- AND it MUST persist a bounded JSON report with `status=error`, `diagnostic_count`, and at least one diagnostic containing stable `code`, `field`, `artifact_role`, optional `path`, and human `message` fields
- AND the diagnostic MUST identify the mismatched config field or artifact role without requiring operators to parse human prose
- AND the command MUST NOT infer replacement paths from ambient state or mutate any source, state, or provider artifact other than the explicit report output path

#### Scenario: Unsupported kind fails closed [r[hermes-orchestration.radar-config-lint.scenario.unsupported-kind]]

- GIVEN a config lint invocation with an unsupported kind
- WHEN the command starts
- THEN Changebot MUST reject the invocation before reading unrelated files or inferring config shape from ambient paths

### Requirement: Nickel typed pipeline config generation [r[hermes-orchestration.nickel-pipeline-config-generation]]

Changebot MUST provide a repo-local Nickel-authored pipeline configuration surface that uses Nickel static type annotations and runtime contracts to generate bounded radar/external-analysis stage config JSON from one human-authored pipeline model.

#### Scenario: Nickel typing rejects malformed pipeline authorship [r[hermes-orchestration.nickel-pipeline-config-generation.scenario.typecheck-rejects-malformed]]

- GIVEN a human-authored Nickel pipeline config with malformed field types, missing required records, or unsupported enum values
- WHEN the operator runs Nickel typechecking/export
- THEN the Nickel layer MUST fail before writing stage config JSON
- AND Changebot MUST NOT infer replacement values from ambient repository, state, provider, or scheduler context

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

Changebot MUST treat Nickel-generated pipeline configs as operator-authored input that still passes through existing Rust `config lint` shape, semantic artifact, and structured diagnostic validation before any pipeline stage executes.

#### Scenario: Rust lint validates Nickel exports in dependency order [r[hermes-orchestration.nickel-pipeline-config-rust-validation.scenario.lint-exported-configs]]

- GIVEN Nickel has exported stage config JSON files for a pipeline
- WHEN the operator or test harness runs `changebot config lint` for each stage in dependency order
- THEN Changebot MUST validate each exported config through the same typed Rust validators and explicit artifact path checks used for hand-authored JSON
- AND any `--output` lint report MUST preserve stable diagnostic codes, fields, artifact roles, optional paths, and human messages

#### Scenario: Nickel does not replace core validation [r[hermes-orchestration.nickel-pipeline-config-rust-validation.scenario.core-validation-remains-rust-owned]]

- GIVEN persisted artifacts, external-analysis observations, reasoning responses, and radar correlation results produced after Nickel export
- WHEN Changebot ingests or correlates those values
- THEN `changebot-core` and shell-boundary Rust validators MUST remain the authority for schemas, bounds, provenance, and fail-closed behavior
- AND Nickel MUST NOT become a dependency of `changebot-core` or the deterministic hot path

#### Scenario: Export is read-only except explicit output files [r[hermes-orchestration.nickel-pipeline-config-rust-validation.scenario.export-read-only]]

- GIVEN an operator exports a Nickel pipeline config
- WHEN Nickel evaluation or any helper wrapper writes generated config files
- THEN the operation MUST write only explicit requested config/manifest paths
- AND it MUST NOT execute scanners, reasoning CLIs, forge providers, repository mutations, or external tool runtimes

### Requirement: Pipeline manifest lint command [r[hermes-orchestration.pipeline-lint-manifest-command]]

Changebot MUST provide a read-only `pipeline lint` command that validates a bounded exported pipeline manifest and runs existing config lint validation for the manifest's explicit stage config paths in dependency order.

#### Scenario: Lint explicit manifest order [r[hermes-orchestration.pipeline-lint-manifest-command.scenario.lint-explicit-order]]

- GIVEN a pipeline manifest with supported schema version, explicit `config_exports`, and `lint_order` entries for extraction-radar, tigerstyle-radar, external-analysis, and radar-correlate
- WHEN the operator runs `changebot pipeline lint --manifest <manifest.json>`
- THEN Changebot MUST run the same Rust config-lint validators for each listed stage in the manifest lint order
- AND Changebot MUST emit a bounded aggregate report with one stage result per linted config

#### Scenario: Reject manifest drift [r[hermes-orchestration.pipeline-lint-manifest-command.scenario.reject-manifest-drift]]

- GIVEN a manifest with an unsupported schema version, duplicate stage kind, unknown stage kind, missing export for an ordered stage, or mismatched order/export kind
- WHEN the operator runs pipeline lint
- THEN Changebot MUST reject the manifest before inferring replacement paths from ambient repository or state directories
- AND the rejection MUST preserve stable structured diagnostic fields when an output report is requested

#### Scenario: Preserve stage diagnostics [r[hermes-orchestration.pipeline-lint-manifest-command.scenario.preserve-stage-diagnostics]]

- GIVEN a manifest whose stage config path points at a semantically invalid config or wrong artifact kind
- WHEN pipeline lint reaches that stage
- THEN Changebot MUST surface the existing `config lint` diagnostic code, field, artifact role, optional path, severity, and human message in the aggregate report
- AND Changebot MUST return nonzero without running Nickel, scanners, reasoning CLIs, forge providers, repository mutations, or external tool runtimes

#### Scenario: Aggregate output is explicit [r[hermes-orchestration.pipeline-lint-manifest-command.scenario.aggregate-output-explicit]]

- GIVEN a pipeline lint invocation with `--output <report.json>`
- WHEN validation succeeds or fails with enough manifest context to report
- THEN Changebot MUST write only that explicit bounded aggregate report path
- AND Changebot MUST NOT write per-stage reports unless they are explicitly requested by another command

### Requirement: Manifest-driven pipeline execution [r[pipeline-run-manifest]]

Changebot MUST provide a manifest-driven pipeline runner that executes supported radar/external-analysis stages from an explicit pipeline manifest after linting each stage immediately before execution, MUST support explicit resume behavior that skips already completed stages only when their deterministic report artifacts validate as fresh evidence for the current stage config, and MUST support read-only operator summaries of emitted run receipts.

#### Scenario: Lint-first successful execution [r[pipeline-run-manifest.scenario.success]]

- GIVEN a valid `changebot.nickel-pipeline.v1` manifest with supported config exports and lint order
- WHEN an operator runs `changebot pipeline run --manifest <manifest> --output <report>`
- THEN Changebot MUST validate the manifest and lint each stage before executing that stage
- AND MUST execute the supported stages in manifest order using explicit config paths and deterministic state directories
- AND MUST write a bounded aggregate report containing per-stage receipts and zero diagnostics.

#### Scenario: Stage lint failure prevents that stage execution [r[pipeline-run-manifest.scenario.lint-failure]]

- GIVEN a manifest whose next stage config export fails lint
- WHEN an operator runs `changebot pipeline run --manifest <manifest> --output <report>`
- THEN Changebot MUST return a nonzero error before invoking that failing stage
- AND MUST write a bounded error report when an explicit output path is provided.

#### Scenario: Unsupported execution stage is rejected [r[pipeline-run-manifest.scenario.unsupported-stage]]

- GIVEN a manifest that names an unsupported stage kind or unsupported schema
- WHEN `pipeline run` parses the manifest
- THEN Changebot MUST fail closed with a structured diagnostic rather than inferring or skipping stage behavior.

#### Scenario: Explicit resume skips completed stages [r[pipeline-run-manifest.scenario.resume-skip-completed]]

- GIVEN a valid `changebot.nickel-pipeline.v1` manifest whose deterministic stage report artifacts already exist for one or more stages
- AND each existing report artifact parses as the expected stage report and is not older than that stage's config export
- WHEN an operator runs `changebot pipeline run --resume --manifest <manifest> --output <report>`
- THEN Changebot MUST validate the manifest and lint each stage before either skipping or executing that stage
- AND MUST skip any stage whose expected report artifact validates as fresh completed-stage evidence
- AND MUST record each skipped stage with `status: "skipped"`, the expected report path, and a bounded aggregate skipped-stage count.

#### Scenario: Resume remains explicit [r[pipeline-run-manifest.scenario.resume-explicit]]

- GIVEN a valid manifest whose deterministic stage report artifacts already exist
- WHEN an operator runs `changebot pipeline run --manifest <manifest> --output <report>` without `--resume`
- THEN Changebot MUST preserve normal execution semantics and MUST NOT skip stages solely because prior report artifacts exist.

#### Scenario: Resume re-executes stale or invalid completed evidence [r[pipeline-run-manifest.scenario.resume-invalid-evidence]]

- GIVEN a valid `changebot.nickel-pipeline.v1` manifest whose expected stage report file exists
- AND the report is malformed, has the wrong report shape, or is older than that stage's config export
- WHEN an operator runs `changebot pipeline run --resume --manifest <manifest> --output <report>`
- THEN Changebot MUST NOT skip that stage solely because the file exists
- AND MUST execute the stage normally after that stage's lint passes.

#### Scenario: JUnit export [r[pipeline-run-manifest.scenario.junit-export]]

- GIVEN a valid exported pipeline manifest
- WHEN an operator runs `changebot pipeline run --manifest <manifest> --junit-output <report.xml>`
- THEN Changebot MUST execute the normal manifest-run path and write a bounded JUnit XML testsuite derived from the same pipeline run report
- AND the JUnit testsuite MUST include one testcase per pipeline stage with skipped stages represented as skipped testcases and non-ok/non-skipped stages represented as failures
- AND the JSON stdout or `--output` report MUST remain the authoritative structured receipt

#### Scenario: JUnit export on bounded error report [r[pipeline-run-manifest.scenario.junit-error-export]]

- GIVEN a manifest run fails after Changebot has constructed a bounded pipeline run report
- WHEN `--junit-output <report.xml>` is present
- THEN Changebot MUST write a JUnit XML testsuite representing the failed report before returning the original nonzero error

#### Scenario: Summarize emitted run receipt [r[pipeline-run-manifest.scenario.summarize-receipt]]

- GIVEN `pipeline run` has emitted an authoritative JSON run receipt
- WHEN an operator runs `changebot pipeline summarize --input <report.json>`
- THEN Changebot MUST derive the summary solely from that JSON receipt
- AND MUST NOT alter pipeline execution, lint, resume, JUnit export, or stage artifact semantics.

### Requirement: Pipeline run side-effect boundary [r[pipeline-run-boundary]]

The manifest-driven runner MUST NOT run Nickel exports, direct external tool adapters beyond existing stage commands, forge providers, repository mutations, or reasoning execute mode.

#### Scenario: Reasoning-capable stages remain dry-run [r[pipeline-run-boundary.scenario.reasoning-dry-run]]

- GIVEN a manifest with extraction, Tiger Style, or radar-correlation stages
- WHEN `pipeline run` executes those stages
- THEN Changebot MUST pass dry-run reasoning controls to those stages
- AND MUST record report artifact paths without executing Hermes/Clankers reasoning calls.

### Requirement: Pipeline receipt summary [r[pipeline-summarize-receipts]]

Changebot MUST provide a read-only pipeline receipt summary command that derives compact operator-facing summaries from bounded `pipeline run` JSON receipts without re-running pipeline stages.

#### Scenario: Text summary for a successful run [r[pipeline-summarize-receipts.scenario.text-success]]

- GIVEN a bounded `PipelineRunReport` JSON receipt with status `ok`
- WHEN an operator runs `changebot pipeline summarize --input <report.json> --format text`
- THEN Changebot MUST print a compact text summary containing the run status, manifest path, stage count, skipped-stage count, diagnostic count, and one bounded line per stage
- AND Changebot MUST exit successfully without reading stage report artifacts or invoking pipeline execution.

#### Scenario: JSON summary for automation [r[pipeline-summarize-receipts.scenario.json-output]]

- GIVEN a bounded `PipelineRunReport` JSON receipt
- WHEN an operator runs `changebot pipeline summarize --input <report.json> --format json --output <summary.json>`
- THEN Changebot MUST write a bounded `pipeline summarize` JSON summary DTO to the explicit output path
- AND stdout MUST contain the same JSON summary when no output-only mode is requested.

#### Scenario: Failed run summary gates nonzero [r[pipeline-summarize-receipts.scenario.failed-run-nonzero]]

- GIVEN a bounded `PipelineRunReport` JSON receipt whose status is not `ok`
- WHEN an operator runs `changebot pipeline summarize --input <report.json>`
- THEN Changebot MUST emit the bounded summary before returning a nonzero error
- AND the summary MUST preserve aggregate status and failing stage status without embedding unbounded diagnostics.

### Requirement: Pipeline SARIF Diagnostic Export [r[pipeline-sarif-export]]

The system MUST provide a read-only pipeline SARIF export command that derives SARIF 2.1.0 output from authoritative Changebot diagnostic JSON receipts.

#### Scenario: Export SARIF from a config lint receipt [r[pipeline-sarif-export.scenario.config-lint]]
- GIVEN a `config lint` JSON report containing structured diagnostics
- WHEN an operator runs `changebot pipeline sarif --input <config-lint-report.json> --output <report.sarif>`
- THEN the command MUST write a SARIF 2.1.0 log containing one SARIF result per diagnostic and rule IDs derived from diagnostic codes

#### Scenario: Export SARIF from a pipeline lint receipt [r[pipeline-sarif-export.scenario.pipeline-lint]]
- GIVEN a `pipeline lint` JSON report containing aggregate or stage diagnostics
- WHEN an operator runs `changebot pipeline sarif --input <pipeline-lint-report.json>`
- THEN the command MUST emit SARIF derived only from the report diagnostics without running stages or re-linting configs

#### Scenario: Export SARIF from a pipeline run receipt [r[pipeline-sarif-export.scenario.pipeline-run]]
- GIVEN a `pipeline run` JSON report containing failed-stage diagnostics
- WHEN an operator runs `changebot pipeline sarif --input <pipeline-run-report.json>`
- THEN the command MUST emit bounded SARIF results for those diagnostics while preserving the run receipt as the source of truth

#### Scenario: Unsupported receipt fails closed [r[pipeline-sarif-export.scenario.unsupported]]
- GIVEN a JSON file that is not a supported Changebot diagnostic receipt
- WHEN an operator runs `changebot pipeline sarif --input <file.json>`
- THEN the command MUST fail closed and MUST NOT synthesize SARIF diagnostics from unsupported shapes

### Requirement: Dogfood review gate [r[hermes-orchestration.dogfood-review-gate]]
Changebot MUST provide a deterministic dogfood review gate that surfaces high-risk reasoning, shell execution, artifact freshness, and operator UX findings before new automation slices are accepted.

#### Scenario: Known audit debt is explicit and bounded [r[hermes-orchestration.dogfood-review-gate.scenario.bounded-known-debt]]
- GIVEN the repository contains known dogfood review findings from prior manual audit
- WHEN the dogfood review gate runs
- THEN the report MUST list those findings by stable rule identifier
- AND the gate MUST fail when any rule exceeds its tracked maximum count

#### Scenario: Operator CLI UX is checked as a process [r[hermes-orchestration.dogfood-review-gate.scenario.process-cli-ux]]
- GIVEN the Changebot binary is available from the build environment
- WHEN dogfood review runs CLI UX checks
- THEN top-level help, version, nested help, and unknown option behavior MUST be checked through the executable boundary instead of only private helper calls

### Requirement: Service Cron Deployment Loop [r[service-cron-deployment-loop]]
The system MUST provide an operator-documented cron or service loop that runs scheduled Changebot workflows, writes stable status artifacts, and exposes alertable summaries without requiring log parsing.

#### Scenario: Cron loop uses stable artifacts [r[service-cron-deployment-loop.scenario.stable-artifacts]]
- GIVEN an operator configures a recurring Changebot schedule
- WHEN the cron or service loop runs
- THEN it MUST write schedule report, rollup, index, last-status, and failure sidecar artifacts under a configured state directory

#### Scenario: Alert command is machine-readable [r[service-cron-deployment-loop.scenario.alert-command]]
- GIVEN a prior schedule run produced status artifacts
- WHEN an operator invokes the documented status or summarize command with fail-on selectors
- THEN Changebot MUST return bounded JSON or text output and MUST use nonzero exit codes when selected alert conditions match

#### Scenario: Deployment example is dry-run safe [r[service-cron-deployment-loop.scenario.dry-run-safe-example]]
- GIVEN an operator copies the example deployment configuration
- WHEN it runs without provider credentials
- THEN Changebot MUST avoid provider mutations, avoid credential lookup, and still produce local status evidence or a stable pre-run failure artifact
