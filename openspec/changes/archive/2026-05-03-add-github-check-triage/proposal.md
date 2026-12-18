## Why

GitHub review orchestration can fetch pull request metadata and diffs, but it does not yet bring GitHub Actions/check-run failures into the bounded CI triage path. Operators need scheduled review runs to surface failing checks and ask Hermes for bounded explanations without scraping unbounded logs.

## What Changes

- Add bounded GitHub check-run retrieval for pull request head commits.
- Include failed check observations in neutral review input data.
- Have review planning emit the existing CI failure triage Hermes/escalation effects from fetched provider failures.
- Preserve forge-neutral core terms and keep GitHub API details in `changebot-std`.

## Capabilities

### Modified Capabilities
- `code-review`: Review input may include bounded CI/check failures and plan their triage effects.
- `forge-integration`: GitHub adapter retrieves check-run summaries for PR head commits.

## Impact

- **Files**: `changebot-core` review input/planning, GitHub std adapter, CLI/docs/OpenSpec.
- **APIs**: Add backward-compatible defaulted `ci_failures` review input field.
- **Testing**: Core CI triage planning tests, GitHub check-run mapping/oversize tests, workspace checks, OpenSpec validation, Nix flake check.
