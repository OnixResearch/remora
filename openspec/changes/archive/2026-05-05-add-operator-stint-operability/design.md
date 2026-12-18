## Context

The current architecture already separates deterministic core planning from shell effects, persists review/schedule dashboards, and validates neutral reasoning effects. The missing product layer is an operator-grade lifecycle for autonomous stints: a run should explain what it chose, what context it used, what budget remained, what it verified, what it committed, and what remains safe to resume.

## Goals / Non-Goals

**Goals:**
- Represent autonomous stints as explicit bounded workflow records.
- Persist compact repo resume packets and OpenSpec active-queue summaries.
- Produce machine-readable receipts for verification, side effects, delegated work, commits, pushes, and post-run review.
- Preserve concise human status output with exactly one next-step recommendation.

**Non-Goals:**
- Moving business logic into a Hermes plugin.
- Allowing Changebot core to call Hermes, Git, forge APIs, or the filesystem.
- Automatically mutating global Hermes memory/skills without an explicit operator-approved tool path.
- Trusting subagent self-reports without parent-side verification evidence.

## Decisions

### 1. Stint state is a bounded shell artifact

**Choice:** Add shell-written `operator-stint.json` and `repo-resume.json` artifacts under an explicit state directory.
**Rationale:** This matches existing scheduler artifact patterns and avoids chat transcript scraping.
**Alternative:** Store state only in Hermes memory. Rejected because it is opaque, global, and hard to validate in CI.

**Implementation:** Core owns bounded DTOs and validation rules for stint summaries; std/CLI gathers repo/OpenSpec/status inputs and writes artifacts.

### 2. Receipts are typed and source-linked

**Choice:** Each side-effect receipt records command/tool kind, bounded arguments or redacted summary, result status, artifact paths, commit/ref identifiers, and validation evidence.
**Rationale:** Operators need durable proof, not prose claims.
**Alternative:** Keep receipts as free-form markdown. Rejected because dashboards and fail-on gates cannot safely consume prose.

**Implementation:** Reuse existing report/dashboard serialization patterns; reject oversized or unsupported receipt variants before reporting success.

### 3. Delegation success requires parent verification

**Choice:** Delegated work receipts remain pending until the orchestrating shell verifies declared files, diffs, tests, commit hashes, or pushed refs.
**Rationale:** Subagent self-reports are not proof.
**Alternative:** Accept child summaries. Rejected because it can report remote or filesystem side effects that never happened.

**Implementation:** Add verification status fields and failure reason codes to delegation receipt artifacts.

### 4. Policy/skill maintenance is suggested, not silently applied

**Choice:** Post-run review may emit bounded `policy_suggestions` and `skill_suggestions` artifacts.
**Rationale:** Skill updates are useful but global side effects should remain explicit.
**Alternative:** Automatically edit Hermes skills from Changebot runs. Rejected for scope and safety.

### 5. Budget awareness is advisory and fail-closed for mutation

**Choice:** Stint records include context/tool/budget thresholds. When thresholds are exceeded, mutable stages are blocked unless an explicit resume token/state artifact is present.
**Rationale:** Near-limit sessions should checkpoint and stop cleanly instead of starting risky work.
**Alternative:** Let the agent decide ad hoc. Rejected because failures are hard to audit.

## Risks / Trade-offs

**Artifact sprawl** → Mitigate with fixed filenames, retention policy, and dashboard indexes.

**Overfitting to Hermes UX** → Keep core model provider-neutral and shell-facing; Hermes-specific wording belongs in docs/policy.

**False sense of verification** → Require every success state to cite concrete command output, artifact paths, commit ids, or pushed refs.

## Validation Plan

- `openspec validate add-operator-stint-operability --strict`
- Core tests for bounds, receipt state transitions, and invalid delegated-success claims.
- CLI/std fixture tests that write and summarize stint/resume/receipt artifacts without tokens or network.
- `git diff --check` and workspace checks before implementation commit.
