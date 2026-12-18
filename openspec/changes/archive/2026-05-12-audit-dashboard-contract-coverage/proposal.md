## Why

The Nickel dashboard contract catalog now exists, but the repo needs a durable source-level grep guard so future dashboard-facing artifact emitters do not drift outside Nickel discovery.

## What Changes

- Add a repo-wide source-literal audit that compares dashboard-facing artifact/schema literals with `config/changebot/dashboard-contracts.ncl`.
- Wire the audit into the existing dashboard-contracts script/Nix check.
- Archive the change after verification.

## Impact

- **Files:** scripts/check-dashboard-contract-coverage.py, scripts/check-dashboard-contracts.sh, docs/check references.
- **Testing:** dashboard-contracts Nix check plus OpenSpec validation.
