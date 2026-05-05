## ADDED Requirements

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
