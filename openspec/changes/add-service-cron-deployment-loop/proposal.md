## Why

The CLI and artifact rails exist, but operators still need a production-ish recurring loop they can copy, monitor, and debug. This change specifies the deployment surface without making Changebot a long-running service by default.

## What Changes

- Add a documented cron/systemd-style loop around schedule, summarize, and status commands.
- Require stable artifact paths and alert selectors for morning operator checks.
- Keep examples dry-run safe and credential-free unless execution is explicitly configured.

## Capabilities

### New Capabilities
- Copyable recurring Changebot deployment loop.
- Alertable status command contract for cron/service routing.

### Modified Capabilities
- Hermes orchestration gains an operational deployment story built on existing artifacts.

## Impact

- Files: `openspec/specs/hermes-orchestration/spec.md`, docs/examples, sample configs, possibly Nix checks.
- APIs: likely docs/config/sample additions more than core API changes.
- Dependencies: no daemon dependency required.
- Testing: shell-script syntax, sample dry-run smoke, status fail-on tests, docs discoverability gate.
