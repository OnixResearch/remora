## MODIFIED Requirements

### Requirement: Provider-backed Review Publication [r[forge-integration.review-publication]]
Forge adapters MUST publish review comments through bounded provider APIs and MUST map neutral inline anchors to true provider inline review endpoints only when the provider contract is explicitly implemented. When no supported inline anchor is present, adapters MUST preserve the issue-thread or summary fallback path without guessing provider positions.

#### Scenario: GitHub inline anchor maps to pull review comment [r[forge-integration.review-publication.github-inline-anchor]]
- GIVEN a review comment with a neutral inline anchor containing commit id, file path, line, and side
- WHEN the GitHub adapter builds the provider request
- THEN it MUST target the pull request review comments endpoint
- AND the request body MUST include the explicit commit id, path, line, side, and bounded body

#### Scenario: Forgejo unsupported inline endpoint falls back [r[forge-integration.review-publication.forgejo-inline-fallback]]
- GIVEN a review comment with a neutral inline anchor
- WHEN the Forgejo/Gitea adapter builds the provider request
- THEN it MUST use the existing issue-thread comment endpoint until a verified inline endpoint contract is implemented
