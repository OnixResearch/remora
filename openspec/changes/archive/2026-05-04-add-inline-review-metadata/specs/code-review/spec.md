## MODIFIED Requirements

### Requirement: Bounded Review Planning [r[code-review.planning]]
Changebot MUST plan review comments from bounded findings and diff observations, and inline review comments MUST only be emitted when an observed neutral diff anchor proves the target path, line, side, and commit. When inline metadata is absent or unsupported and summary fallback is enabled, Changebot MUST avoid fabricating inline positions and MUST produce a bounded summary fallback instead.

#### Scenario: Inline anchor is required for inline comment [r[code-review.planning.inline-anchor-required]]
- GIVEN a deterministic finding with a file path and line range
- AND the diff observation has no matching inline anchor
- WHEN Changebot plans review effects with inline comments enabled and summary fallback enabled
- THEN the plan MUST not emit a provider inline comment effect for that finding
- AND the plan MUST emit a bounded summary review fallback

#### Scenario: Matching inline anchor is attached [r[code-review.planning.inline-anchor-attached]]
- GIVEN a deterministic finding with a file path and one-based line range
- AND the diff observation contains a matching bounded inline anchor for that path and line
- WHEN Changebot plans review effects with inline comments enabled
- THEN the emitted review comment MUST include the neutral inline anchor metadata
