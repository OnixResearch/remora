# Changebot Nickel policy

- `schema.ncl` defines the closed operator policy contract.
- `default.ncl` is the repo-local default policy.

Export for runtime use:

```bash
nickel export config/changebot/default.ncl > /tmp/changebot-config.json
changebot config --input /tmp/changebot-config.json
```

The Rust CLI validates exported JSON again before using it.
