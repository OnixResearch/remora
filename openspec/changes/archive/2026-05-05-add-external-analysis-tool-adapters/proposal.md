## Why

Changebot already has several tool-specific seams: Hermes/Clankers reasoning, extraction-radar scanner artifacts, `jscpd`-style clone reports, Tiger Style quality findings, and Vericoder-informed boundary concepts. The next improvement is to make that pattern explicit and reusable so additional tools such as `../vericoder-mvp/` can be incorporated as bounded evidence sources without coupling `changebot-core` to their runtime crates, CLIs, worktrees, or private paths.

## What Changes

- **External analysis tool artifacts**: Define a neutral, schema-versioned artifact model for tool observations with provenance, bounds, digests, no-mutation evidence, and structured diagnostics.
- **Tool adapter registry**: Add an explicit shell-side registry/config seam for supported tool artifact kinds and optional execution profiles.
- **Vericoder adapter path**: Treat Vericoder as a bounded external tool source that may provide proof/trajectory/code-span evidence through validated artifacts, not as a core dependency.
- **Correlation readiness**: Let extraction radar, Tiger Style radar, and future Vericoder evidence be joined by stable artifact references and normalized spans.

## Scope

In scope:
- OpenSpec requirements for the neutral adapter/artifact boundary.
- Bounded shell-side parsing/execution expectations.
- Operator-visible reports and fail-closed validation behavior.
- Vericoder MVP as the first motivating non-runtime-coupled adapter.

Out of scope:
- Direct dependency on Vericoder runtime crates from `changebot-core`.
- Automatic source rewrites, forge publication, or repository mutation from tool findings.
- Trusting raw tool stdout/stderr, private absolute paths, source snippets, credentials, or ambient checkout state.

## Impact

- **Core**: new deterministic DTOs/validators for external analysis observations and evidence references.
- **Std/CLI**: shell adapters for loading fixture/tool artifacts and, later, invoking configured tools explicitly.
- **Docs**: operator policy/examples for registering tool artifacts and Vericoder evidence.
- **Testing**: valid/invalid artifact fixtures, malformed/oversized input tests, no-mutation evidence tests, and CLI smoke tests.
