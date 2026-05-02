# Depbot Configuration

Depbot keeps core invariants in Rust and uses Nickel only for external operator policy.

## Nickel source of truth

The repo-local default policy is:

```text
config/depbot/default.ncl
```

It is checked by:

```bash
nickel typecheck config/depbot/default.ncl
nickel export config/depbot/default.ncl > /tmp/depbot-config.json
```

Then validate the exported runtime JSON with the Rust CLI:

```bash
depbot config --input /tmp/depbot-config.json
```

A planning run can consume the same exported config:

```bash
depbot plan --input plan-input.json --config /tmp/depbot-config.json
```

## Boundary rule

Nickel is for typed, mergeable project/operator policy: bounds presets, update grouping, forge capabilities, review tone, and verification gates. The exported JSON is still validated by Rust before use.

Nickel must not replace `depbot-core` validation for Hermes responses, planning invariants, capability checks, or bounded fail-closed behavior.
