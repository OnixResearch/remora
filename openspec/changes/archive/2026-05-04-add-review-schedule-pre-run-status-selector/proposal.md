## Why

Cron dashboards can now see a pre-run setup failure through `review-schedule status`, but they cannot distinguish that setup-failure path from normal scheduled review failures with a first-class count or selector. Operators need stable machine-readable status fields and thresholds without parsing stderr or inferring from mode strings.

## What Changes

- Add a bounded pre-run failure count to schedule status output.
- Add a stable `pre_run_failure` fail-on selector for status threshold handling.
- Document the selector and count in operator/cron docs.

## Verification

- Unit tests cover pre-run failure status JSON/text and selector matching.
- OpenSpec validation passes.
- Full Rust/Nix verification passes.
