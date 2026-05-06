## Why

The Vericoder wrapper proves the external-analysis pattern, but Changebot should generalize it for additional tools without runtime coupling or policy ambiguity.

## What Changes

- Add an external-analysis adapter registry concept with bounded wrapper contracts.
- Require provenance, capabilities, source artifact refs, no-mutation evidence, and stable diagnostics for every adapter.
- Keep imported evidence advisory/report-only unless a later OpenSpec grants gate authority.

## Capabilities

### New Capabilities
- Multi-tool external analysis adapter registry.
- Dashboard-ready normalized external evidence from explicit artifacts.

### Modified Capabilities
- Code review/radar summaries can correlate more tool sources while preserving deterministic authority boundaries.

## Impact

- Files: `openspec/specs/code-review/spec.md`, external-analysis CLI/config, docs, fixtures.
- APIs: adapter descriptors and wrapper commands/config entries.
- Dependencies: no core runtime dependency on external tools.
- Testing: positive/negative adapter fixtures, stale/malformed artifact tests, correlation dashboard tests.
