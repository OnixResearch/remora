## Phase 1: Dogfood review gate foundation

- [x] Create OpenSpec package for dogfood review hardening.
- [x] Add repo-local static/black-box dogfood review checker with structured output and bounded baseline debt.
- [x] Wire the dogfood review checker into Nix checks.
- [x] Lower dogfood baseline counts for reasoning argv/tempfile risks by moving prompts to stdin and removing predictable temp capture files.
- [x] Add follow-up remediation slices that lower baseline counts for command-output execution risks.
- [x] Lower dogfood baseline count for pipeline resume freshness by checking report artifacts against stage input artifacts as well as configs.
- [x] Lower dogfood baseline count for credentialed plaintext HTTP transport by requiring HTTPS provider API base URLs.
- [x] Lower dogfood baseline count for fixed test/shell temp paths by generating unique temp paths.
- [x] Lower dogfood baseline count for CLI god-module debt by splitting CLI implementation into bounded include modules.
- [x] Add external-analysis/Tiger Style rule ingestion so dogfood can consume non-local analyzer findings.

## Phase 2: Verification

- [x] Run the dogfood review checker directly.
- [x] Run focused Rust tests/clippy and OpenSpec validation.
- [x] Run the new Nix check and update evidence in the implementation summary.
