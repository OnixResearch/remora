# Changebot Configuration

Changebot keeps core invariants in Rust and uses Nickel only for external operator policy.

## Nickel source of truth

The repo-local default policy is:

```text
config/changebot/default.ncl
```

It is checked by:

```bash
nickel typecheck config/changebot/default.ncl
nickel export config/changebot/default.ncl > /tmp/changebot-config.json
```

Then validate the exported runtime JSON with the Rust CLI:

```bash
changebot config --input /tmp/changebot-config.json
```

A planning run can consume the same exported config:

```bash
changebot plan --input plan-input.json --config /tmp/changebot-config.json
```

## Boundary rule

Nickel is for typed, mergeable project/operator policy: bounds presets, update grouping, forge capabilities, provider publication enablement, review tone, and verification gates. The exported JSON is still validated by Rust before use.

Provider publication defaults to disabled. To publish to Forgejo/Gitea, an exported policy must explicitly set `publication.enabled = true`, choose `provider = "Forgejo"` or `"Gitea"`, and provide the `publication.forgejo` API base URL, repository identity, branches, token environment variable name, and response byte bound. Disabled publication must leave provider configuration null so Changebot does not infer ambient forge defaults.

Nickel must not replace `changebot-core` validation for Hermes responses, planning invariants, capability checks, or bounded fail-closed behavior.
