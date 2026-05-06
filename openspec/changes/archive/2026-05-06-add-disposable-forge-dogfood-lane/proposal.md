## Why

Changebot has strong fixture, dry-run, review, schedule, and operator evidence rails, but the remaining confidence gap is real forge behavior. A disposable-repository dogfood lane gives operators repeatable end-to-end proof without risking production repositories.

## What Changes

- Add a guarded disposable forge dogfood lane for Forgejo/Gitea and later GitHub-compatible providers.
- Require explicit disposable target evidence, pushed-ref evidence, bounded checks, and allowlisted execution policy before provider mutation.
- Persist operator receipts that show exactly what was attempted, skipped, published, or blocked.

## Capabilities

### New Capabilities
- Disposable forge dogfood: real provider smoke over a throwaway repository.
- Provider execution readiness receipts: machine-readable proof before publication.

### Modified Capabilities
- Forge publication: gains a production-safety dogfood lane without changing provider-neutral domain terms.

## Impact

- Files: `openspec/specs/forge-integration/spec.md`, `docs/operator-policy.md`, provider-shell tests, CLI/schedule config.
- APIs: likely adds a CLI/subcommand or schedule mode for disposable forge dogfood.
- Dependencies: no new core dependency; provider execution stays in shell.
- Testing: fake transport tests, local disposable fixture, optional credentialed smoke, strict OpenSpec validation.
