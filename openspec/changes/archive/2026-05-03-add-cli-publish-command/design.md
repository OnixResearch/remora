## Context

The existing publication layer in `changebot-std::publication` validates guarded execution reports and publishes neutral drafts through `ForgeClient`. The Forgejo/Gitea adapter implements `ForgeClient::open_change_request`, but only tests currently instantiate it.

## Goals / Non-Goals

**Goals:**
- Provide `changebot publish --execution-report <json> --config <json> (--dry-run | --execute)`.
- Refuse provider calls unless config publication is explicitly enabled.
- Validate the same guarded execution evidence used by the shell publication layer.
- Resolve tokens only in execute mode.
- Emit bounded structured JSON suitable for Hermes cron.

**Non-Goals:**
- Add GitHub/GitLab adapters.
- Store provider credentials.
- Infer repository/provider settings from ambient git remotes.

## Decisions

### 1. CLI remains a thin shell

**Choice:** The CLI reads bounded JSON files, validates config, constructs the provider-specific `ForgeClient`, then delegates guarded evidence validation to `changebot-std::publication`.

**Rationale:** This preserves the functional-core / imperative-shell boundary and avoids duplicating evidence checks in the root crate.

### 2. Dry-run validates without credentials

**Choice:** Dry-run uses a local no-network forge implementation so operators can validate report evidence and config shape before setting a token.

**Rationale:** This supports dry-run-first operation without touching provider secrets.

### 3. Execute uses configured Forgejo/Gitea only

**Choice:** Execute mode requires enabled publication with explicit Forgejo/Gitea config and constructs a real Forgejo/Gitea client.

**Rationale:** Provider publication must fail closed on disabled or incomplete config and must not infer ambient forge defaults.
