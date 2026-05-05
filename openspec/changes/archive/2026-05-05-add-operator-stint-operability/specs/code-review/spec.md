## ADDED Requirements

### Requirement: Post-run review hook [r[code-review.post-run-review-hook]]

Changebot MUST provide a bounded post-run review summary for operator stints that records whether code, specs, docs, policy, or skills changed; what verification ran; whether commits and pushes occurred; whether the worktree is clean; and the single next action recommended for the operator.

#### Scenario: No-op run is explicit [r[code-review.post-run-review-hook.scenario.no-op-explicit]]

- GIVEN an operator stint finishes without code, spec, doc, policy, skill, or artifact improvements
- WHEN Changebot writes the post-run review
- THEN the summary MUST mark the run as a no-op with a bounded reason code and supporting receipts
- AND it MUST either identify the blocker that prevented useful work or recommend exactly one next action to remove the blocker

#### Scenario: Delegated work is independently verified [r[code-review.post-run-review-hook.scenario.delegation-verified]]

- GIVEN a delegated worker reports that it changed files, ran tests, committed, pushed, or published artifacts
- WHEN the parent stint writes post-run review
- THEN Changebot MUST mark the delegated work successful only after parent-side verification confirms the declared file paths, diffs, test receipts, commit hashes, pushed refs, or artifact handles
- AND unverified delegated claims MUST remain pending or failed with a machine-readable reason code

#### Scenario: Turn-end status is concise and complete [r[code-review.post-run-review-hook.scenario.concise-status]]

- GIVEN a stint has completed, checkpointed, or failed
- WHEN Changebot emits a human-readable status summary
- THEN the summary MUST include what changed, what was verified, current dirty state, commit/push status, and exactly one recommended next step with a short reason
- AND it MUST be derived from structured receipts rather than unbounded prose logs
