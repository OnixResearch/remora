# Depbot Nickel policy

- `schema.ncl` defines the closed operator policy contract.
- `default.ncl` is the repo-local default policy.

Export for runtime use:

```bash
nickel export config/depbot/default.ncl > /tmp/depbot-config.json
depbot config --input /tmp/depbot-config.json
```

The Rust CLI validates exported JSON again before using it.
