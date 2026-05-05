## ADDED Requirements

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
