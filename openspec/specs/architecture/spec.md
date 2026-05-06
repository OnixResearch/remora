# architecture Specification

## Purpose
TBD - created by archiving change define-hermes-changebot-architecture. Update Purpose after archive.
## Requirements
### Requirement: Functional Core Boundary [r[architecture.functional-core-boundary]]

`changebot-core` MUST contain deterministic domain types and planning functions only. It MUST NOT perform filesystem, network, Git, forge API, scheduler, wall-clock, package-manager, static-analysis scanner, clone-detection tool, artifact file reading, or Hermes/reasoning operations.

#### Scenario: Core emits effects as data [r[architecture.functional-core-boundary.scenario.effects-as-data]]

- GIVEN repository metadata, dependency observations, policy options, and an injected timestamp
- WHEN the core plans an update run
- THEN it returns an update plan and explicit effect descriptions for the shell to perform
- AND it does not perform the effects itself

#### Scenario: Core rejects ambient dependencies [r[architecture.functional-core-boundary.scenario.no-ambient-io]]

- GIVEN a core planning function
- WHEN it needs time, configuration, release metadata, scanner observations, or reasoning guidance
- THEN those inputs are supplied as arguments or prior bounded observations
- AND the core does not read ambient process state

#### Scenario: Clone scanner output is normalized before core use [r[architecture.functional-core-boundary.scenario.clone-scanner-normalized]]

- GIVEN an external duplicate-code scanner emits raw JSON, paths, snippets, similarity scores, or backend diagnostics
- WHEN Changebot evaluates extraction-radar candidates
- THEN the shell MUST validate and normalize that scanner output into bounded core-owned observations before core ranking or planning
- AND the core MUST NOT invoke the scanner, read files, traverse repositories, or parse raw scanner payloads directly

#### Scenario: Radar source artifacts are normalized before core use [r[architecture.functional-core-boundary.scenario.radar-artifacts-normalized]]

- GIVEN existing extraction-radar and Tiger Style quality-radar JSON artifacts exist under operator-provided paths
- WHEN Changebot evaluates radar-correlation priority
- THEN the shell MUST validate schema versions, artifact bounds, source paths, and bounded observation shapes before passing correlation inputs into core ranking
- AND the core MUST NOT read artifact files, traverse repositories, invoke scanners, parse raw scanner payloads, or inspect source text directly

### Requirement: Imperative Shell Boundary [r[architecture.imperative-shell-boundary]]

`changebot-std` and the root binary SHALL perform all side effects by interpreting core effect descriptions and feeding validated observations back into the core, including scanner execution, filesystem traversal, and static-analysis adapter calls.

#### Scenario: Shell interprets effects [r[architecture.imperative-shell-boundary.scenario.interprets-effects]]

- GIVEN a core plan containing Git, forge, package-manager, check, scanner, and reasoning effect descriptions
- WHEN the shell executes the plan
- THEN each effect is handled by the matching adapter
- AND adapter results are validated before being passed back into core logic

#### Scenario: Scanner unavailable is structured [r[architecture.imperative-shell-boundary.scenario.scanner-unavailable]]

- GIVEN extraction radar is configured with a scanner binary or adapter that is missing, incompatible, or fails startup
- WHEN the shell attempts to collect scanner observations
- THEN it MUST return a structured backend-unavailable diagnostic
- AND it MUST NOT silently fall back to lower-confidence analysis without recording the fallback in the report artifacts

### Requirement: Tiger Style Bounds [r[architecture.tigerstyle-bounds]]

Every run MUST apply explicit bounds for repositories, manifests, dependency candidates, update batches, review files, review hunks, review comments, retries, repair attempts, release-note context, CI log context, generated diff size, queued change requests, scanner files, clone clusters, code regions, snippet bytes, candidate count, reasoning candidates, source radar artifacts, radar-correlation overlaps, and per-candidate quality findings.

#### Scenario: Bound violation fails closed [r[architecture.tigerstyle-bounds.scenario.bound-violation]]

- GIVEN an update, review, schedule, or extraction-radar run with more candidates than the configured maximum
- WHEN planning evaluates the run
- THEN it returns a structured bound violation
- AND it does not produce unbounded shell effects

#### Scenario: Retry limits are explicit [r[architecture.tigerstyle-bounds.scenario.retry-limits]]

- GIVEN a failing check, scanner adapter, reasoning request, or transient adapter failure
- WHEN retry policy is evaluated
- THEN the maximum attempts and backoff policy are explicit inputs
- AND the plan escalates instead of retrying indefinitely

#### Scenario: Correlation bound violation fails closed [r[architecture.tigerstyle-bounds.scenario.correlation-bound-violation]]

- GIVEN radar correlation receives more source artifacts, candidates, findings, overlaps, or dashboard items than the configured maximum
- WHEN correlation inputs are validated or ranked
- THEN Changebot MUST return a structured bound violation or explicit truncation marker according to policy
- AND it MUST NOT produce unbounded shell effects, unbounded reports, or unbounded reasoning requests

### Requirement: Workflow Model [r[architecture.workflow-model]]

The core MUST model dependency updates, code review, CI failure triage, security patching, and extraction radar as explicit workflow kinds that share neutral planning, policy, and effect-description infrastructure.

#### Scenario: Dependency update can request review [r[architecture.workflow-model.scenario.update-requests-review]]

- GIVEN a dependency update plan has produced a change request
- WHEN policy requires automated review before human notification
- THEN the next workflow can consume the neutral change request and diff observations as code review input
- AND no workflow depends on GitHub-specific pull-request terminology

#### Scenario: Workflow kind selects bounded policy [r[architecture.workflow-model.scenario.workflow-policy]]

- GIVEN a run policy containing dependency-update, code-review, and extraction-radar limits
- WHEN a workflow is planned
- THEN the core applies the bounds for that workflow kind explicitly
- AND unsupported workflow kinds return structured errors instead of falling through to defaults

#### Scenario: Extraction radar is report-only [r[architecture.workflow-model.scenario.extraction-radar-report-only]]

- GIVEN extraction radar has ranked duplicate or similar-code clusters across configured repositories
- WHEN the first extraction-radar workflow completes
- THEN it MUST produce report/dashboard artifacts only
- AND it MUST NOT publish forge comments, apply source rewrites, create branches, or mutate scanned repositories

### Requirement: Explicit Error Surface [r[architecture.explicit-error-surface]]

The system MUST use explicit error enums for core validation, planning, adapter capability mismatch, policy rejection, and shell execution failures.

#### Scenario: Invalid configuration is structured [r[architecture.explicit-error-surface.scenario.invalid-configuration]]

- GIVEN a configuration with ambiguous grouping policy or missing bounds
- WHEN the core validates it
- THEN validation returns a structured error identifying the invalid field
- AND no repository effects are produced

### Requirement: Tiger Style quality adapter boundary [r[architecture.tigerstyle-quality-adapter-boundary]]

Changebot MUST keep Tiger Style tool execution, filesystem traversal, Cargo/Nix invocation, raw stdout/stderr capture, and raw NDJSON parsing outside `changebot-core`; the deterministic core MUST only receive validated bounded Tiger Style observations and policy inputs.

#### Scenario: Shell executes Tiger Style tooling [r[architecture.tigerstyle-quality-adapter-boundary.scenario.shell-executes-tooling]]

- GIVEN an operator enables Tiger Style quality radar for an explicit repository root
- WHEN Changebot runs the radar through a real tool backend
- THEN `changebot-std` or the CLI MUST execute the configured Tiger Style command
- AND `changebot-core` MUST receive only bounded parsed observations and runner metadata
- AND `changebot-core` MUST NOT read files, spawn processes, inspect environment variables, or depend on the `../tigerstyle/` checkout

#### Scenario: Fixture input preserves deterministic tests [r[architecture.tigerstyle-quality-adapter-boundary.scenario.fixture-input]]

- GIVEN a test or dry-run provides fixture-compatible Tiger Style NDJSON
- WHEN the shell adapter parses the fixture
- THEN it MUST validate the same bounded observation schema used for real tool output
- AND malformed, oversized, or unsupported rows MUST fail closed before core planning accepts them

#### Scenario: Core applies explicit quality bounds [r[architecture.tigerstyle-quality-adapter-boundary.scenario.core-bounds]]

- GIVEN Tiger Style observations exceed configured maximum findings, path length, message length, suggestion length, per-file aggregate count, or artifact size
- WHEN the quality report is planned
- THEN the core MUST return a structured bound violation or explicit truncation marker according to policy
- AND it MUST NOT produce unbounded dashboard or reasoning effects

### Requirement: Operator receipt boundary [r[architecture.operator-receipt-boundary]]

Changebot MUST model operator stint, resume, verification, side-effect, delegation, commit, push, and post-run review records as bounded data while keeping all filesystem, Git, forge, process, scheduler, and reasoning interactions in the shell.

#### Scenario: Core validates receipt shapes only [r[architecture.operator-receipt-boundary.scenario.core-validates-shapes]]

- GIVEN the shell has observed command output, Git status, OpenSpec state, forge responses, or delegated work summaries
- WHEN those observations are converted into operator receipts
- THEN `changebot-core` MUST validate only bounded receipt shapes, state transitions, reason codes, and required evidence fields
- AND it MUST NOT read files, invoke Git, inspect OpenSpec directories, call delegates, or contact forge/reasoning providers directly

#### Scenario: Shell links evidence before success [r[architecture.operator-receipt-boundary.scenario.shell-links-evidence]]

- GIVEN a receipt claims a verification, commit, push, delegated side effect, or artifact write succeeded
- WHEN the shell serializes the final stint status
- THEN the receipt MUST cite concrete bounded evidence such as command status, artifact path, commit hash, ref name, pushed remote/ref, or parent-side verification result
- AND claims without required evidence MUST be reported as pending or failed rather than successful

### Requirement: External analysis tool artifact boundary [r[architecture.external-analysis-tool-artifact-boundary]]

Changebot MUST normalize every external analysis tool output through a shell-side, schema-versioned, bounded artifact boundary before any observation reaches `changebot-core`.

#### Scenario: Shell validates external tool artifact [r[architecture.external-analysis-tool-artifact-boundary.scenario.shell-validates-artifact]]

- GIVEN an operator provides an artifact from Vericoder, Tiger Style, a clone scanner, jscpd, or another configured analysis tool
- WHEN Changebot imports the artifact
- THEN the shell MUST validate schema version, tool kind, provenance, bounds, source artifact references, normalized observation shapes, diagnostics, and no-mutation evidence before passing observations to core logic
- AND `changebot-core` MUST NOT parse raw tool stdout, inspect tool worktrees, invoke tool binaries, read source files, or depend on runtime crates from the external tool

#### Scenario: Unsupported tool kind fails closed [r[architecture.external-analysis-tool-artifact-boundary.scenario.unsupported-tool-kind]]

- GIVEN an external analysis artifact declares an unknown schema version, unsupported tool kind, unsupported observation kind, or unsupported mutation capability
- WHEN Changebot validates the artifact
- THEN validation MUST return a structured diagnostic and reject the unsupported observations
- AND Changebot MUST NOT silently downgrade the artifact into lower-confidence findings without recording the rejection reason

#### Scenario: Tool provenance is preserved without secrets [r[architecture.external-analysis-tool-artifact-boundary.scenario.provenance-no-secrets]]

- GIVEN an accepted external analysis artifact contains backend provenance
- WHEN Changebot writes import, report, dashboard, or correlation artifacts
- THEN those artifacts MUST preserve bounded tool kind, tool version, invocation/profile identifier, source artifact id, and content digest
- AND they MUST NOT store provider credentials, environment variables, raw private absolute paths, raw stdout/stderr, or unbounded source snippets

#### Scenario: No-mutation evidence gates trust [r[architecture.external-analysis-tool-artifact-boundary.scenario.no-mutation-evidence]]

- GIVEN an external analysis tool claims it only inspected repositories
- WHEN Changebot accepts its observations for report or correlation use
- THEN the artifact MUST include bounded no-mutation evidence or an explicit diagnostic explaining why no-mutation evidence is unavailable
- AND observations lacking required no-mutation evidence MUST remain rejected or advisory according to explicit policy

### Requirement: Vericoder evidence import boundary [r[architecture.vericoder-evidence-import-boundary]]

Changebot MUST incorporate Vericoder-style proof, trajectory, oracle, and normalized span evidence through bounded artifact adapters rather than linking `changebot-core` to Vericoder runtime crates or trusting Vericoder claims as mutation authority.

#### Scenario: Vericoder artifact lowers to normalized observations [r[architecture.vericoder-evidence-import-boundary.scenario.normalized-observations]]

- GIVEN a Vericoder MVP artifact contains proof trajectory ids, oracle status, normalized spans, selected-text digests, backend provenance, and diagnostics
- WHEN Changebot imports the artifact through the configured adapter
- THEN the shell MUST lower it into core-owned external-analysis observations with bounded text fields, bounded ids, bounded confidence/diagnostic metadata, and source artifact references
- AND the core MUST treat those observations as report/correlation evidence, not as direct authorization to rewrite repositories, publish forge comments, or change gate status

#### Scenario: Vericoder runtime is not required [r[architecture.vericoder-evidence-import-boundary.scenario.runtime-not-required]]

- GIVEN Changebot is built, tested, or run without the `../vericoder-mvp/` checkout
- WHEN external analysis import is disabled or fixture artifacts are supplied
- THEN Changebot MUST still build and run deterministic tests without Vericoder runtime crates, ambient checkout paths, or Vericoder CLI availability
- AND any configured Vericoder execution profile MUST fail with a structured backend-unavailable diagnostic when the tool is absent

### Requirement: Shell risk dogfood rules [r[architecture.shell-risk-dogfood-rules]]
The shell-boundary implementation MUST be covered by deterministic dogfood review rules for risky process execution, unbounded output capture, predictable temporary files, credentialed plaintext HTTP, path/freshness assumptions, and large-module maintainability budgets.

#### Scenario: Risky shell patterns fail on regression [r[architecture.shell-risk-dogfood-rules.scenario.regression-fails]]
- GIVEN a risky pattern has an explicit known-debt maximum count
- WHEN a change adds another occurrence of that pattern
- THEN the dogfood review gate MUST fail before the new occurrence is accepted
- AND the report MUST identify the rule, severity, path, and line for review

#### Scenario: Remediation can lower baseline debt [r[architecture.shell-risk-dogfood-rules.scenario.remediation-lowers-baseline]]
- GIVEN a follow-up remediation removes a known risky pattern
- WHEN the dogfood review baseline is updated
- THEN the maximum count for the affected rule MUST decrease or the rule MUST be removed from known debt

#### Scenario: Non-local analyzer findings are ingested [r[architecture.shell-risk-dogfood-rules.scenario.external-analyzer-ingestion]]
- GIVEN Tiger Style or external-analysis artifacts from a non-local analyzer are supplied to the dogfood checker
- WHEN those artifacts contain findings, observations, or diagnostics
- THEN the dogfood review gate MUST convert them into stable dogfood rule findings
- AND the gate MUST fail when the imported finding counts exceed the tracked baseline

### Requirement: Provider Request URL Construction [r[architecture.provider-request-url-construction]]

Provider adapters MUST construct credentialed HTTP request URLs through bounded shell-local helpers that validate API base URLs, reject invalid path segments, and percent-encode dynamic query values before request execution.

#### Scenario: Discovery query values cannot inject parameters [r[architecture.provider-request-url-construction.scenario.query-injection-blocked]]

- GIVEN a configured provider adapter lists open change requests for a branch name containing query metacharacters
- WHEN the shell builds the provider request URL
- THEN the branch name MUST be encoded as one query value
- AND it MUST NOT introduce additional provider query parameters

#### Scenario: Provider path segments remain fail-closed [r[architecture.provider-request-url-construction.scenario.path-segments-fail-closed]]

- GIVEN a provider owner, repository, change request id, commit id, or status identifier containing `/`, `?`, or `#`
- WHEN the shell validates the provider request inputs
- THEN Changebot MUST reject the request before token lookup or provider transport execution
