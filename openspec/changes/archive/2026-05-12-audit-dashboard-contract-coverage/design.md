## Context

`changebot dashboard contracts` and `config/changebot/dashboard-contracts.ncl` declare the external dashboard-facing contract catalog. The missing prevention rail is source coverage: a future `*-dashboard.json` or schedule summary/status schema literal could be added in Rust without updating Nickel.

## Decision

Use a bounded Python source grep script rather than parsing Rust ASTs.

- The check scans `src/` and `crates/` for dashboard/status/summary/index/rollup literals.
- The expected dashboard-facing set must match the Nickel manifest exported by `nickel export`.
- Known non-dashboard internal report/test literals are explicitly allowlisted.

## Risks

- **False positives:** mitigated with a visible allowlist in the script.
- **False negatives:** mitigated by checking both artifact-path literals and schema-version literals.
