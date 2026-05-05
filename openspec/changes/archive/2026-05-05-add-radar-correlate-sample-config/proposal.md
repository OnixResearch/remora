## Why

Operators now run a multi-artifact radar pipeline: extraction radar, Tiger Style radar, optional external-analysis import, then radar correlation. The JSON config shape is easy to miswire by hand, especially around optional external-analysis report handoffs. A `radar-correlate sample` command can emit a valid conservative config from explicit paths and make the happy path copyable.

## What Changes

- Add `changebot radar-correlate sample` to generate a bounded radar-correlation config JSON.
- Support stdout and `--output <path>` modes.
- Include explicit extraction candidates path, one Tiger Style source, optional external-analysis path, conservative policy/bounds defaults, and no ambient source discovery.
- Document the sample flow in README/operator policy.

## Impact

- **Files**: `src/cli.rs`, README, operator docs, OpenSpec.
- **API**: New subcommand only; existing `radar-correlate --config` behavior is unchanged.
- **Testing**: CLI unit tests, live sample→radar-correlate smoke, focused cargo checks, OpenSpec validation, diff checks.
