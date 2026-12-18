# code-review Specification

## Purpose
TBD - created by archiving change define-hermes-remora-architecture. Update Purpose after archive.
## Requirements
### Requirement: Code Review Workflow [r[code-review.workflow]]
The system MUST support a forge-agnostic code review workflow that analyzes change request diffs, bounded deterministic findings, and bounded CI/check/status failure observations from supported provider adapters; produces bounded review findings/comments/summaries; may request Hermes reasoning for complex diffs and CI failures; and can escalate low-confidence or exhausted-repair cases without publishing unsafe comments.

#### Scenario: Provider check failures produce triage effects [r[code-review.workflow.scenario.provider-check-failures]]
- GIVEN a bounded code review input containing failed check or status observations below the repair attempt limit
- WHEN the review plan is created
- THEN the plan MUST include bounded Hermes CI-failure explanation requests for those failures
- AND the plan MUST reject failures whose log excerpts exceed configured CI log bounds

### Requirement: Review Findings and Comments [r[code-review.findings-comments]]

Review output MUST distinguish deterministic findings, Hermes-assisted findings, human escalation notes, and forge publication effects. Comments MUST reference neutral file paths and line ranges without requiring GitHub-specific review APIs. Inline review comments MUST only be emitted when an observed neutral diff anchor proves the target path, line, side, and commit for an addition, unchanged context line, or supported deletion-side line. Multi-line inline anchors MUST carry explicit start-line and start-side metadata only when the observed diff proves the same-file range. When inline metadata is absent or unsupported and summary fallback is enabled, Remora MUST avoid fabricating inline positions, MUST produce a bounded summary fallback, and MUST emit bounded escalation evidence explaining that the requested inline comment could not be anchored.

#### Scenario: Finding becomes neutral comment draft [r[code-review.findings-comments.scenario.comment-draft]]

- GIVEN a validated review finding with severity, category, file path, line range, rationale, and suggested remediation
- WHEN publication is allowed by policy and adapter capability
- THEN the core emits a neutral `PostReviewComment` or `SubmitReview` effect description
- AND the shell maps it to the selected forge's review/comment API or to a neutral dry-run publication report

#### Scenario: Low-confidence finding escalates instead of posting [r[code-review.findings-comments.scenario.low-confidence-escalates]]

- GIVEN a review finding below the configured confidence threshold
- WHEN policy disallows low-confidence automated comments
- THEN the plan emits an escalation effect or summary-only review
- AND it does not publish the low-confidence comment directly

#### Scenario: Inline anchor is required for inline comment [r[code-review.findings-comments.scenario.inline-anchor-required]]

- GIVEN a deterministic finding with a file path and line range
- AND the diff observation has no matching inline anchor
- WHEN Remora plans review effects with inline comments enabled and summary fallback enabled
- THEN the plan MUST not emit a provider inline comment effect for that finding
- AND the plan MUST emit a bounded summary review fallback
- AND the plan MUST emit bounded escalation evidence explaining that the requested inline comment could not be anchored

#### Scenario: Matching inline anchor is attached [r[code-review.findings-comments.scenario.inline-anchor-attached]]

- GIVEN a deterministic finding with a file path and one-based line range
- AND the diff observation contains matching bounded inline anchors for that path and line range, including addition, unchanged context, or supported deletion-side anchors
- WHEN Remora plans review effects with inline comments enabled
- THEN the emitted review comment MUST include the neutral inline anchor metadata
- AND multi-line comments MUST include explicit range-start metadata only when matching observed start and terminal anchors exist

#### Scenario: Forgejo/Gitea diff anchors are explicit [r[code-review.findings-comments.scenario.forgejo-inline-anchors]]

- GIVEN a Forgejo/Gitea review input fetch has a bounded diff and explicit head commit SHA
- WHEN the shell parses added, unchanged context, or deletion diff lines
- THEN it MUST attach bounded right-side anchors for additions/context and bounded left-side anchors for deletions with head commit id, file path, one-based line, and side metadata
- AND it MUST fail closed when anchor counts exceed configured review comment bounds

### Requirement: Review publication reports SHALL expose comment channel evidence [r[code-review.publication-channel-evidence]]

Review publication reports SHALL include bounded per-comment details that identify whether each posted review comment used a true inline review-comment channel or an issue-thread fallback channel, plus a machine-readable neutral routing reason code for the selected route and bounded aggregate counts for those routing reason codes.

#### Scenario: Inline comment report detail [r[code-review.publication-channel-evidence.scenario.inline-detail]]

- GIVEN a review comment effect with validated inline anchor metadata
- AND the selected provider publishes the comment through a true inline review-comment endpoint
- WHEN Remora writes the review publication report
- THEN the matching comment detail SHALL report `channel = "inline"`
- AND the matching comment detail SHALL include a stable routing reason code for inline publication
- AND the aggregate routing-code counts SHALL include the inline routing code
- AND the report SHALL include the provider result id and URL
- AND existing posted comment counts and URL lists SHALL remain present

#### Scenario: Fallback comment report detail [r[code-review.publication-channel-evidence.scenario.fallback-detail]]

- GIVEN a review comment effect without usable inline publication metadata or provider inline support
- WHEN Remora publishes the comment through the issue-thread fallback path
- THEN the matching comment detail SHALL report `channel = "issue-thread"`
- AND the matching comment detail SHALL include a bounded machine-readable routing reason code
- AND the aggregate routing-code counts SHALL include that fallback routing code
- AND the report SHALL include the provider result id and URL

### Requirement: Review fetch inline anchor coverage evidence [r[code-review.review-fetch-inline-anchor-coverage]]

Review fetch and review orchestration MUST persist bounded inline-anchor coverage evidence derived from fetched or supplied `CodeReviewInput` so operators can audit observed inline-anchor availability without scanning raw diffs.

#### Scenario: Review fetch writes coverage artifact [r[code-review.review-fetch-inline-anchor-coverage.scenario.fetch-artifact]]

- GIVEN review-fetch writes a fetched review input artifact
- WHEN the input contains bounded inline anchors
- THEN the command MUST write an inline-anchor coverage artifact with total, left-side, right-side, and per-file counts
- AND the CLI report MUST include the coverage artifact path

#### Scenario: Review orchestration records input coverage [r[code-review.review-fetch-inline-anchor-coverage.scenario.orchestration-artifact]]

- GIVEN review-orchestrate persists `review-input.json`
- WHEN the input has zero or more bounded inline anchors
- THEN it MUST also persist a bounded inline-anchor coverage artifact and include it in orchestration stages

#### Scenario: Coverage is neutral evidence [r[code-review.review-fetch-inline-anchor-coverage.scenario.neutral-evidence]]

- GIVEN provider-specific or saved review input retrieval produced anchors
- WHEN coverage evidence is written
- THEN it MUST expose neutral counts and file paths only
- AND it MUST NOT include provider credentials, raw tokens, or provider-specific position payloads

### Requirement: Review orchestration dashboard artifact [r[code-review.review-dashboard-artifact]]

Review orchestration MUST write a bounded consolidated dashboard artifact that summarizes review, inline-anchor coverage, and optional publication routing evidence without storing provider secrets, raw provider payloads, or provider-specific position data.

#### Scenario: Dashboard joins fixed review artifacts [r[code-review.review-dashboard-artifact.scenario.fixed-artifacts]]

- GIVEN review orchestration has produced review, inline-anchor coverage, and publication reports
- WHEN the orchestration finishes
- THEN it MUST write `review-dashboard.json`
- AND the dashboard MUST include source artifact paths and bounded counts for findings, effects, escalation reason codes, inline-anchor totals, and publication routing reason codes
- AND the orchestration report MUST include the dashboard artifact path

### Requirement: Review report escalation note summary [r[code-review.report-escalation-notes]]

Review report artifacts MUST expose bounded escalation-note summaries derived from review planning effects so operators can audit fallback and escalation reasons without inspecting raw effects. Each note MUST include a bounded machine-readable reason code alongside human-readable reason text, and the report MUST include bounded aggregate counts by reason code for dashboard consumers.

#### Scenario: Unanchored inline fallback note is visible [r[code-review.report-escalation-notes.unanchored-inline]]

- GIVEN review planning emits an escalation because a requested inline comment could not be anchored
- WHEN the CLI writes a review report artifact
- THEN the report MUST include an escalation note with the reason, machine-readable reason code, and bounded finding metadata
- AND the report MUST include aggregate counts keyed by machine-readable reason code
- AND the report MUST NOT include provider secrets or provider-specific position payloads in the note or aggregate counts

#### Scenario: Unknown escalation reason remains bounded [r[code-review.report-escalation-notes.unknown-code]]

- GIVEN review planning emits an escalation reason without a recognized stable code
- WHEN the CLI writes a review report artifact
- THEN the note MUST use a bounded unknown reason code
- AND it MUST preserve the human-readable reason text

#### Scenario: No escalation effects [r[code-review.report-escalation-notes.empty]]

- GIVEN review planning emits no escalation effects
- WHEN the CLI writes a review report artifact
- THEN the report MUST include an empty escalation-note list and zero count

### Requirement: Hermes-Assisted Review [r[code-review.hermes-assisted]]

Hermes-assisted review MUST be represented as bounded `AskHermes` effects with explicit purpose, constrained context, and validated response schema before any comment or patch suggestion is published.

#### Scenario: Hermes reviews complex diff [r[code-review.hermes-assisted.scenario.complex-diff]]

- GIVEN a diff segment within configured context limits and deterministic pre-analysis observations
- WHEN policy requests reasoning-heavy review
- THEN the core emits an `AskHermes` effect for review analysis with an expected schema
- AND the shell validates the Hermes response before converting it into findings or comments

#### Scenario: Suggested patch remains explicit effect data [r[code-review.hermes-assisted.scenario.suggested-patch]]

- GIVEN Hermes proposes a code change for a review finding
- WHEN the response validates against patch policy and allowed file bounds
- THEN the shell records a patch-series observation for the core to plan from
- AND applying or publishing the patch remains an explicit shell effect

### Requirement: CI Failure Triage [r[code-review.ci-failure-triage]]

The system MUST support bounded CI failure triage as a code review workflow that summarizes failing checks, asks Hermes for repair guidance when allowed, and produces comments or patch effects only after schema validation.

#### Scenario: Failing check explanation [r[code-review.ci-failure-triage.scenario.explain-failure]]

- GIVEN a change request with failed checks and bounded logs
- WHEN triage policy allows automated explanation
- THEN the plan includes a review summary or Hermes request explaining likely causes
- AND malformed or over-limit logs are rejected or escalated without publication

#### Scenario: Repair attempt limit [r[code-review.ci-failure-triage.scenario.repair-limit]]

- GIVEN a failing check with a configured maximum number of repair attempts
- WHEN the repair attempt count reaches the bound
- THEN the plan escalates to human review
- AND it does not request another Hermes repair loop

### Requirement: Scheduled Review Iteration [r[code-review.scheduled-review-iteration]]

The system MUST provide a scheduler-friendly review iteration entrypoint that processes an explicit bounded operator-configured list of repositories and change requests, MAY expand that list from explicitly enabled provider open-change-request discovery without inferring ambient forge state, and MUST support a stricter dogfood fixture validation profile for local no-side-effect scheduler/operator status dogfood.

#### Scenario: Dogfood fixture contract rejects unsafe schedule config [r[code-review.scheduled-review-iteration.scenario.dogfood-fixture-contract]]

- GIVEN a review-schedule config selected for operator-stint dogfood fixture validation
- WHEN `remora config lint --kind review-schedule --profile dogfood-fixture --input <config>` runs
- THEN the CLI MUST reject configs that enable publication, provider discovery, real-looking token environment names, over-limit repository or change-request counts, invalid run or retention bounds, or missing dry-run-safe provider settings
- AND the CLI MUST return bounded structured diagnostics with stable machine-readable codes before provider token lookup, provider calls, reasoning process execution, or schedule execution

#### Scenario: Dogfood shell lints alternate fixture before schedule execution [r[code-review.scheduled-review-iteration.scenario.dogfood-shell-contract-preflight]]

- GIVEN `scripts/check-operator-stint-dogfood.sh` is run with the default fixture or an explicit `SCHEDULE_CONFIG_SOURCE`
- WHEN the script copies the fixture into its output artifact directory
- THEN it MUST run the dogfood fixture config-lint profile against the copied config before invoking `review-schedule`
- AND if lint fails it MUST fail before normal schedule report, rollup, index, or last-status artifacts are created

#### Scenario: Dogfood fixture gate proves source, runtime, shell, and docs stay aligned [r[code-review.scheduled-review-iteration.scenario.dogfood-fixture-nix-gate]]

- GIVEN the repository exposes a Nix dogfood fixture contract check
- WHEN the check runs
- THEN it MUST typecheck the Nickel fixture source, verify checked-in JSON freshness against Nickel export, run Rust dogfood fixture lint, run the operator-stint dogfood script, and assert operator docs name the fixture/script/override surface
- AND the check MUST fail when any one of those source-of-truth, runtime-contract, shell-execution, or documentation surfaces drifts

### Requirement: Review schedule last status artifact [r[code-review.scheduled-review-iteration.last-status-artifact]]

The system MUST write a bounded root `review-schedule-last-status.json` artifact for every successfully constructed `review-schedule status` report before fail-on exit enforcement returns a nonzero alert.

#### Scenario: Status sidecar records matched selectors [r[code-review.scheduled-review-iteration.last-status-artifact.scenario.matched-selectors]]

- GIVEN a schedule state directory whose latest root artifacts or pre-run failure sidecar produce a status report
- WHEN an operator runs `review-schedule status --state-dir <dir>` with configured or explicit fail-on selectors
- THEN the CLI MUST write `review-schedule-last-status.json` at the schedule state root
- AND the artifact MUST include bounded stable selector names, matched selector names, status health, alerting state, mode, pre-run failure count, and latest source artifact paths
- AND the artifact MUST be written before returning nonzero for matched fail-on selectors so cron dashboards can explain alerts without parsing stderr
- AND the artifact MUST NOT scan child run directories or include raw provider payloads, raw diffs, provider positions, tokens, or secrets

### Requirement: Extraction radar report [r[code-review.extraction-radar]]

Remora MUST provide a bounded report-only extraction-radar workflow that detects, normalizes, filters, ranks, and reports duplicate or similar-code clusters across explicitly configured repositories without mutating source trees or publishing forge comments.

#### Scenario: Multi-repository clone clusters become candidates [r[code-review.extraction-radar.multi-repo-candidates]]

- GIVEN an operator config lists repositories below the extraction-radar repository bound
- AND a shell-side scanner adapter emits bounded clone clusters for those repositories
- WHEN extraction radar runs
- THEN Remora MUST normalize each accepted cluster into core-owned extraction candidates with stable cluster id, repository references, workspace-relative file paths, bounded spans, language, similarity score, duplicated line/token counts, backend provenance, and selected-text digests
- AND it MUST reject or truncate clusters that exceed configured region, snippet, path, repository, or candidate bounds

#### Scenario: Generated and vendor code is excluded [r[code-review.extraction-radar.exclusions]]

- GIVEN scanner output contains generated, vendored, dependency-cache, target/build, snapshot, or explicitly excluded paths
- WHEN extraction radar lowers scanner output
- THEN Remora MUST exclude those regions before ranking candidates
- AND the report MUST include bounded exclusion counts by machine-readable reason code without copying raw scanner payloads

#### Scenario: Candidates are ranked for extraction value [r[code-review.extraction-radar.ranking]]

- GIVEN normalized extraction candidates remain after filtering
- WHEN Remora builds the extraction report
- THEN it MUST rank candidates deterministically using bounded evidence such as repository spread, duplicated size, similarity score, language, path role, churn hint when available, and plausible shared-boundary suitability
- AND ties MUST be resolved stably without depending on filesystem enumeration order

#### Scenario: Report artifacts are fixed and bounded [r[code-review.extraction-radar.artifacts]]

- GIVEN an extraction-radar run has accepted scanner observations
- WHEN the run completes
- THEN Remora MUST write fixed artifacts for radar input, normalized candidates, final extraction report, and dashboard summary under the explicit state directory
- AND those artifacts MUST include schema versions and source artifact paths
- AND they MUST NOT include provider tokens, raw provider payloads, unbounded raw snippets, ambient absolute paths, or secrets

#### Scenario: No mutation during radar [r[code-review.extraction-radar.no-mutation]]

- GIVEN extraction radar scans one or more local repositories
- WHEN the run completes successfully or with a structured scanner/reasoning error
- THEN Remora MUST NOT modify scanned repository source files, create branches, apply rewrites, or write helper/proof artifacts into scanned repositories
- AND tests MUST prove this no-mutation behavior with fixture repositories

#### Scenario: Vericoder radar concepts are imported safely [r[code-review.extraction-radar.vericoder-reference]]

- GIVEN implementation reuses ideas or code from `../vericoder-mvp`
- WHEN that code is adapted for Remora
- THEN the reused surface MUST be limited to boundary-safe concepts such as normalized spans, selected-text digests, backend provenance, no-mutation planning evidence, and artifact validation
- AND Remora core MUST keep owned models and MUST NOT depend on Vericoder runtime crates unless a later shared-crate OpenSpec proves the boundary

### Requirement: Extraction radar dashboard [r[code-review.extraction-radar-dashboard]]

Extraction radar MUST emit a compact dashboard artifact for cron and operator consumers that summarizes candidate and exclusion evidence without requiring dashboards to parse raw scanner output.

#### Scenario: Dashboard summarizes extraction candidates [r[code-review.extraction-radar-dashboard.summary]]

- GIVEN extraction radar writes a final report
- WHEN it writes `extraction-dashboard.json`
- THEN the dashboard MUST include candidate count, high-confidence extraction count, repository count, language counts, excluded cluster counts by reason, top candidate ids, and source artifact paths
- AND it MUST remain bounded by configured dashboard item limits

#### Scenario: Empty scan remains actionable [r[code-review.extraction-radar-dashboard.empty]]

- GIVEN scanner observations contain no accepted duplicate or similar-code clusters after filtering
- WHEN extraction radar writes report artifacts
- THEN the dashboard MUST record zero accepted candidates, exclusion counts when available, scanner backend provenance, and a non-alert healthy status

### Requirement: Tiger Style quality radar [r[code-review.tigerstyle-quality-radar]]

Remora MUST support a report-only Tiger Style quality radar workflow that analyzes explicitly configured repositories or fixture inputs, normalizes Tiger Style findings into bounded forge-neutral reports, and writes operator-safe artifacts without mutating source files or publishing comments in the first slice.

#### Scenario: Report-only radar writes artifacts [r[code-review.tigerstyle-quality-radar.scenario.report-artifacts]]

- GIVEN an explicit repository root, output directory, rollout profile, and Tiger Style input backend
- WHEN the operator runs Tiger Style quality radar
- THEN Remora MUST write bounded `tigerstyle-radar-input.json`, `tigerstyle-findings.json`, `tigerstyle-report.json`, and `tigerstyle-dashboard.json` artifacts
- AND the report MUST include stable counts by lint, group, severity, crate, file, fixability, run status, and rollout profile
- AND the dashboard MUST NOT include raw stdout, raw stderr, provider payloads, environment variables, credentials, or unbounded source snippets

#### Scenario: No source mutation [r[code-review.tigerstyle-quality-radar.scenario.no-mutation]]

- GIVEN a repository with Tiger Style findings
- WHEN quality radar runs in its first report-only mode
- THEN Remora MUST NOT apply cargo fixes, edit source files, create suppressions, publish forge comments, or mutate repository state
- AND all writes MUST be limited to the explicit output/state directory

#### Scenario: Rollout profile is explicit [r[code-review.tigerstyle-quality-radar.scenario.rollout-profile]]

- GIVEN an operator selects `smoke`, `boundary-first`, `inventory-only`, or `hard-gate` policy
- WHEN findings are summarized
- THEN the report MUST record the selected profile and threshold policy
- AND any alert/gate status MUST be derived from explicit configured thresholds rather than implicit tool defaults
- AND unsupported profile names MUST fail closed before tool execution when they affect command scope or gating behavior

#### Scenario: Finding normalization is bounded [r[code-review.tigerstyle-quality-radar.scenario.finding-normalization]]

- GIVEN Tiger Style NDJSON rows with lint, group, severity, file, line, column, message, suggestion, applicability, principle, and crate metadata
- WHEN the shell adapter lowers rows into Remora observations
- THEN every accepted row MUST have workspace-relative bounded paths, bounded text fields, stable severity/fixability values, and bounded optional suggestion text
- AND rows with malformed JSON, unsupported versions, impossible locations, or over-limit fields MUST be rejected or reported as structured adapter failures

#### Scenario: Future extraction join uses quality evidence [r[code-review.tigerstyle-quality-radar.scenario.extraction-join-seam]]

- GIVEN extraction radar and Tiger Style quality radar have both produced bounded dashboard artifacts for configured repositories
- WHEN a future join workflow ranks extraction candidates
- THEN it MAY use repeated Tiger Style findings on duplicated code as ranking evidence
- AND this quality radar workflow MUST remain useful without requiring extraction radar to run

### Requirement: Radar correlation prioritization [r[code-review.radar-correlation]]

Remora MUST provide a bounded report-only radar-correlation workflow that consumes previously generated extraction-radar and Tiger Style quality-radar artifacts, correlates duplicate/similar-code candidates with repeated quality findings, and emits prioritized extraction evidence without mutating source repositories or publishing forge comments.

#### Scenario: Correlated quality findings raise extraction priority [r[code-review.radar-correlation.scenario.priority-evidence]]

- GIVEN extraction-radar artifacts contain accepted duplicate or similar-code candidates
- AND Tiger Style quality-radar artifacts contain bounded findings for the same configured repositories
- WHEN radar correlation runs
- THEN Remora MUST compute bounded overlap evidence between extraction candidate regions and Tiger Style finding locations using repository reference, workspace-relative path, and line-span intersection
- AND the prioritized report MUST expose deterministic score components for extraction evidence, quality evidence, repeated lint/group/severity evidence, and final rank
- AND ties MUST be resolved stably without depending on filesystem enumeration order

#### Scenario: Missing or stale source artifacts are structured [r[code-review.radar-correlation.scenario.artifact-diagnostics]]

- GIVEN one or more configured extraction or Tiger Style source artifacts are missing, stale, malformed, unsupported, or over the configured artifact bound
- WHEN radar correlation validates inputs
- THEN Remora MUST return or report structured machine-readable diagnostics for each rejected source artifact
- AND it MUST NOT silently re-run scanners, infer ambient repository state, or fall back to raw source analysis

#### Scenario: Fixed report artifacts are operator-safe [r[code-review.radar-correlation.scenario.fixed-artifacts]]

- GIVEN radar correlation completes with zero or more accepted overlaps and optional external-analysis correlations
- WHEN the run writes outputs
- THEN Remora MUST write `radar-correlation-input.json`, `radar-correlation-overlaps.json`, `radar-correlation-report.json`, and `radar-correlation-dashboard.json` under the explicit state directory
- AND those artifacts MUST include schema versions, source artifact paths, candidate counts, correlated candidate counts, unmatched finding counts, top candidate ids, and bounded counts by lint, group, severity, repository, reason code, external tool kind, and external match reason
- AND they MUST NOT include provider tokens, raw provider payloads, raw scanner payloads, raw stdout, raw stderr, unbounded source snippets, environment variables, ambient absolute paths, or secrets

#### Scenario: Empty correlation remains useful [r[code-review.radar-correlation.scenario.empty-correlation]]

- GIVEN source radar artifacts are valid but no Tiger Style findings overlap extraction candidate regions
- WHEN radar correlation writes report artifacts
- THEN the dashboard MUST record zero correlated candidates, accepted source artifact counts, unmatched finding counts when available, and a non-alert status unless explicit policy thresholds say otherwise
- AND extraction radar and Tiger Style radar MUST remain independently useful without requiring correlation to run

### Requirement: Radar correlation dashboard [r[code-review.radar-correlation-dashboard]]

Radar correlation MUST emit a compact dashboard artifact for cron and operator consumers that summarizes quality-weighted extraction priority and report-only external-analysis evidence without requiring dashboards to parse raw source radar artifacts or detailed correlation arrays.

#### Scenario: Dashboard summarizes joined radar evidence [r[code-review.radar-correlation-dashboard.scenario.summary]]

- GIVEN radar correlation writes a final report
- WHEN it writes `radar-correlation-dashboard.json`
- THEN the dashboard MUST include bounded totals for source artifacts, extraction candidates, Tiger Style findings, overlaps, correlated candidates, high-priority candidates, unmatched findings, diagnostics by reason code, and top candidate ids
- AND it MUST include bounded external-analysis observation count, external correlation count, external correlated candidate count, external top candidate ids, counts by external tool kind, and counts by external match reason
- AND it MUST remain bounded by configured dashboard item limits

#### Scenario: Dashboard remains safe without external evidence [r[code-review.radar-correlation-dashboard.scenario.no-external-evidence]]

- GIVEN radar correlation runs without configured external-analysis artifacts
- WHEN it writes `radar-correlation-dashboard.json`
- THEN external-analysis dashboard summary fields MUST be present as zero counts and empty bounded lists
- AND the dashboard MUST NOT infer ambient external tool state or execute external tools

### Requirement: Post-run review hook [r[code-review.post-run-review-hook]]

Remora MUST provide a bounded post-run review summary for operator stints that records whether code, specs, docs, policy, or skills changed; what verification ran; whether commits and pushes occurred; whether the worktree is clean; and the single next action recommended for the operator.

#### Scenario: No-op run is explicit [r[code-review.post-run-review-hook.scenario.no-op-explicit]]

- GIVEN an operator stint finishes without code, spec, doc, policy, skill, or artifact improvements
- WHEN Remora writes the post-run review
- THEN the summary MUST mark the run as a no-op with a bounded reason code and supporting receipts
- AND it MUST either identify the blocker that prevented useful work or recommend exactly one next action to remove the blocker

#### Scenario: Delegated work is independently verified [r[code-review.post-run-review-hook.scenario.delegation-verified]]

- GIVEN a delegated worker reports that it changed files, ran tests, committed, pushed, or published artifacts
- WHEN the parent stint writes post-run review
- THEN Remora MUST mark the delegated work successful only after parent-side verification confirms the declared file paths, diffs, test receipts, commit hashes, pushed refs, or artifact handles
- AND unverified delegated claims MUST remain pending or failed with a machine-readable reason code

#### Scenario: Turn-end status is concise and complete [r[code-review.post-run-review-hook.scenario.concise-status]]

- GIVEN a stint has completed, checkpointed, or failed
- WHEN Remora emits a human-readable status summary
- THEN the summary MUST include what changed, what was verified, current dirty state, commit/push status, and exactly one recommended next step with a short reason
- AND it MUST be derived from structured receipts rather than unbounded prose logs

### Requirement: External Analysis Adapter Registry [r[external-analysis-adapter-registry]]
The system MUST support a bounded registry of external analysis adapter wrappers that normalize explicit tool artifacts into Remora external-analysis reports without coupling core workflows to tool runtimes.

#### Scenario: Adapter declares capabilities and provenance [r[external-analysis-adapter-registry.scenario.capability-provenance]]
- GIVEN an external analysis adapter is configured
- WHEN Remora wraps or imports its artifact
- THEN the resulting report MUST include bounded tool kind, version, invocation identity, capabilities, source artifact references, and no-mutation evidence

#### Scenario: Unsupported adapter output fails closed [r[external-analysis-adapter-registry.scenario.unsupported-output]]
- GIVEN an adapter output is missing, malformed, stale, oversized, or has unsupported capabilities
- WHEN Remora validates the artifact
- THEN it MUST reject the artifact with stable diagnostics before correlation, review, or dashboard use

#### Scenario: External evidence remains advisory [r[external-analysis-adapter-registry.scenario.advisory-only]]
- GIVEN external analysis evidence correlates with extraction or review findings
- WHEN Remora summarizes dashboards
- THEN it MUST label the evidence as advisory/report-only unless an explicit future policy changes gate authority

### Requirement: Interactive review assistant [r[code-review.interactive-review-assistant]]

Remora MUST support bounded forge-neutral interactive review conversations initiated from provider comments, explicit CLI input, or scheduled operator events. The deterministic core MUST model interaction events, command intents, selected context, planned replies, review-control state changes, and escalation outcomes as data. The shell MUST validate provider payloads and reasoning responses before any reply, state transition, or publication effect is emitted.

#### Scenario: Clarification question becomes bounded reply [r[code-review.interactive-review-assistant.scenario.clarification-reply]]

- GIVEN a provider comment mentions the configured Remora identity and asks about an existing review finding
- AND the shell validates the provider event, actor, change request, referenced finding id, and bounded comment body
- WHEN interaction planning runs with reasoning enabled
- THEN Remora MUST select only bounded review, diff, finding, policy, and conversation context for the reasoning request
- AND it MUST validate the typed reply before emitting a neutral `PostReviewReply` effect
- AND the reply artifact MUST cite source finding ids or state that no matching finding was available

#### Scenario: Review control command updates state [r[code-review.interactive-review-assistant.scenario.control-command]]

- GIVEN an authorized actor posts a supported review-control command such as pause, resume, resolve, rereview, or summarize
- WHEN the shell lowers the provider event into a neutral interaction command
- THEN core planning MUST update review automation state only through an explicit bounded state-transition result
- AND unsupported, unauthorized, ambiguous, or over-limit commands MUST produce a structured diagnostic without publishing provider mutations

#### Scenario: Conversation history is bounded [r[code-review.interactive-review-assistant.scenario.history-bounds]]

- GIVEN a change request has many prior comments or assistant replies
- WHEN Remora prepares interaction context
- THEN it MUST include at most the configured number of recent or referenced interaction events
- AND it MUST preserve a truncation marker or diagnostic rather than passing unbounded conversation history to reasoning

### Requirement: Review finishing touches and autofix proposals [r[code-review.finishing-touches]]

Remora MUST support CodeRabbit-class finishing-touch workflows, including suggested fixes, unit-test generation, docstring generation, code simplification, and merge-conflict resolution, as explicit bounded proposal artifacts. Applying a proposal MUST require guarded execution and verification evidence; reasoning output MUST NOT directly mutate source, publish patches, mark comments resolved, or approve a change request.

#### Scenario: Suggested fix is proposed before apply [r[code-review.finishing-touches.scenario.suggested-fix-proposal]]

- GIVEN a validated review finding whose remediation is eligible for generated patch suggestions
- WHEN Remora requests or receives a proposed fix
- THEN the proposal MUST be normalized into bounded patch-series or structural-edit data with file path, hunk, rationale, confidence, and source finding ids
- AND the shell MUST write a proposal artifact before any workspace mutation
- AND malformed, oversized, binary, generated, vendored, or policy-disallowed edits MUST fail closed

#### Scenario: Unit-test or docstring generation remains guarded [r[code-review.finishing-touches.scenario.test-docstring-guarded]]

- GIVEN an operator or authorized interaction requests generated tests or docstrings
- WHEN Remora prepares finishing-touch work
- THEN it MUST produce bounded proposal artifacts and required verification commands
- AND applying those artifacts MUST go through the same guarded apply/check/report path used for other Remora mutations

#### Scenario: Merge-conflict resolution is advisory first [r[code-review.finishing-touches.scenario.conflict-resolution-advisory]]

- GIVEN a change request has a merge conflict observation from a provider or local Git check
- WHEN conflict-resolution assistance is requested
- THEN Remora MAY produce a bounded conflict-resolution proposal with affected files, conflict markers, rationale, and required checks
- AND it MUST NOT force-push, rebase, resolve conflicts, or mark the provider conflict resolved without explicit guarded execution evidence

### Requirement: Review walkthrough artifact [r[code-review.review-walkthrough]]

Remora MUST emit a human-facing bounded walkthrough artifact for review runs that summarizes the change purpose, changed files, notable risk areas, CI status, inline-comment coverage, suggested labels/reviewers when policy enables them, and optional lightweight sequence or flow summaries derived from bounded observations.

#### Scenario: Walkthrough summarizes changed files [r[code-review.review-walkthrough.scenario.changed-files]]

- GIVEN review input contains bounded changed-file and diff metadata
- WHEN review orchestration writes dashboard artifacts
- THEN it MUST also write a walkthrough artifact or walkthrough section containing file groups, additions/deletions, detected roles, risk summaries, and source artifact paths
- AND it MUST avoid raw unbounded diffs, provider secrets, credentials, and provider-specific position payloads

#### Scenario: Sequence summary is optional and bounded [r[code-review.review-walkthrough.scenario.sequence-summary]]

- GIVEN review policy enables sequence or flow summaries for supported languages
- WHEN Remora generates a walkthrough
- THEN any sequence summary MUST be derived from bounded parsed observations or validated reasoning output
- AND missing parser support MUST result in an omitted section with a diagnostic rather than a failed review

### Requirement: Pre-merge reviewer lifecycle [r[code-review.pre-merge-reviewer-lifecycle]]

Remora MUST support a bounded pre-merge lifecycle that can request changes, hold approval, report pending status, or approve only from explicit deterministic review, comment-resolution, and pre-merge check evidence. Provider-specific review-state actions MUST remain adapter effects and MUST be gated by capability negotiation and policy.

#### Scenario: Request changes when blocking findings exist [r[code-review.pre-merge-reviewer-lifecycle.scenario.request-changes]]

- GIVEN review planning emits blocking findings above the configured severity/confidence threshold
- AND provider policy enables reviewer-state publication
- WHEN Remora prepares publication effects
- THEN it MUST emit a neutral request-changes review-state effect with bounded rationale and source finding ids
- AND providers without equivalent support MUST report a capability mismatch or configured fallback without pretending the change is blocked

#### Scenario: Approval requires resolved findings and passing checks [r[code-review.pre-merge-reviewer-lifecycle.scenario.approval-gated]]

- GIVEN prior Remora blocking findings have provider resolution evidence or no longer reproduce
- AND required deterministic pre-merge checks pass
- WHEN approval policy is enabled
- THEN Remora MAY emit a neutral approve review-state effect
- AND it MUST fail closed if resolution evidence, check evidence, authorization, or provider capability is missing

### Requirement: Review knowledge base and scoped instructions [r[code-review.knowledge-base]]

Remora MUST support bounded repository and organization knowledge artifacts containing code guidelines, learned preferences, issue references, prior review decisions, path-based instructions, and AST-scoped instructions. Knowledge artifacts MUST include provenance, scope, confidence or authority, freshness metadata, and explicit bounds, and MUST be selected deterministically before optional reasoning uses them.

#### Scenario: Guideline files become review criteria [r[code-review.knowledge-base.scenario.guideline-files]]

- GIVEN a repository contains configured guideline files such as `AGENTS.md`, `CLAUDE.md`, `.cursorrules`, or project policy files
- WHEN Remora builds review context
- THEN the shell MUST read only explicitly configured or discovered allowlisted guideline paths within bounds
- AND it MUST normalize them into bounded knowledge observations with source paths and digests

#### Scenario: Learned preference is scoped and auditable [r[code-review.knowledge-base.scenario.learning-scope]]

- GIVEN an authorized reviewer states a durable project preference in an interaction
- WHEN Remora proposes a learning
- THEN it MUST write a report-only learning suggestion with repository or organization scope, provenance event id, confidence, expiration/review metadata, and affected selectors
- AND it MUST NOT silently mutate global memory or apply the learning to unrelated repositories

#### Scenario: Path and AST instructions are matched deterministically [r[code-review.knowledge-base.scenario.path-ast-instructions]]

- GIVEN knowledge policy contains path glob rules or AST selector rules
- WHEN review context is assembled for a finding or file
- THEN Remora MUST attach only matching bounded instructions
- AND invalid selectors, overbroad matches, or over-limit instruction sets MUST produce structured diagnostics

### Requirement: Analyzer catalog for review and security findings [r[code-review.analyzer-catalog]]

Remora MUST support a bounded catalog of configured linter, quality, security, and static-analysis tool adapters whose outputs are normalized into review/security observations with declared capabilities, severities, provenance, and no-mutation evidence. Analyzer results MUST remain advisory or report-only unless explicit policy grants gate authority.

#### Scenario: Analyzer descriptor declares capabilities [r[code-review.analyzer-catalog.scenario.descriptor-capabilities]]

- GIVEN an analyzer adapter is configured
- WHEN Remora validates the adapter descriptor
- THEN it MUST require tool kind, version or version command, supported languages, finding categories, severity mapping, execution mode, output schema, bounds, and mutation capability declaration
- AND unsupported descriptors MUST fail config lint before tool execution

#### Scenario: Security finding is normalized [r[code-review.analyzer-catalog.scenario.security-finding-normalized]]

- GIVEN a supported security scanner emits a bounded finding artifact
- WHEN Remora imports or executes the analyzer
- THEN it MUST normalize accepted findings into workspace-relative paths, optional line spans, severity, CWE/CVE or rule ids when available, remediation text, provenance, and source artifact references
- AND malformed, oversized, or secret-bearing fields MUST be rejected or redacted before review planning

### Requirement: Issue workflow [r[code-review.issue-workflow]]

Remora MUST support bounded issue creation, issue enrichment, and issue-planning workflows as report-first artifacts that can optionally publish to supported providers through explicit capability and credential gates.

#### Scenario: Finding can create issue draft [r[code-review.issue-workflow.scenario.issue-draft]]

- GIVEN a review, analyzer, CI, or radar finding is not appropriate for a change-request comment
- WHEN policy enables issue drafting
- THEN Remora MUST produce a neutral issue draft with title, body, labels, source finding ids, severity, repository ref, and deduplication key
- AND provider publication MUST remain disabled until explicit issue publication config and capabilities pass validation

#### Scenario: Existing issue is enriched [r[code-review.issue-workflow.scenario.issue-enrichment]]

- GIVEN a provider issue or configured issue artifact is linked to a change request
- WHEN Remora enriches the issue
- THEN it MUST add bounded context, related findings, proposed plan steps, and source artifact references
- AND it MUST avoid raw provider payloads, credentials, and unbounded conversation history

#### Scenario: Issue planner produces implementation plan [r[code-review.issue-workflow.scenario.issue-planner]]

- GIVEN an issue draft or fetched issue plus bounded repository knowledge
- WHEN issue planning runs
- THEN Remora MUST produce a bounded plan artifact with goals, non-goals, affected areas, risks, verification commands, and open questions
- AND any reasoning used to draft the plan MUST be validated before publication or downstream implementation use
