## Why

Review-product contracts have a direct discovery command, while pipeline/dashboard consumers currently infer Nickel manifest location and authority from docs or generated files. A compact discovery receipt would let dashboards and cron integrations locate the pipeline Nickel manifest and authority without hardcoded paths.

## What Changes

- **Discovery command**: Add a read-only CLI surface such as `changebot pipeline contracts` or `changebot pipeline template` that emits bounded JSON describing the Nickel pipeline manifest path, schema version, authority mode, and export command.
- **Nickel comparison rail**: Extend the pipeline check script to compare CLI discovery output against the exported Nickel manifest.
- **Docs**: Document the discovery receipt as metadata only, not a parallel schema format.

## Capabilities

### Modified Capabilities
- `hermes-orchestration`: Pipeline dashboard integrations can discover Nickel contract metadata without parsing prose or assuming repo paths.

## Impact

- **Files**: CLI dispatch/help/tests, pipeline check script, README/config docs.
- **APIs**: New read-only JSON discovery command.
- **Dependencies**: No new dependencies.
- **Testing**: CLI output tests, Nickel export comparison, pipeline check script.
