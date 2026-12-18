## Context

Review planning already consumes neutral `CodeReviewInput`. Forgejo/Gitea publication exists behind the neutral forge client, and HTTP transport is already bounded in `changebot-std`.

## Decisions

### 1. Retrieval stays in the shell

**Choice:** Implement provider retrieval in `changebot-std` / CLI only.
**Rationale:** Fetching metadata and diffs performs network and credential I/O and must not enter `changebot-core`.

### 2. Raw diff maps to bounded observations

**Choice:** Fetch the raw `.diff` endpoint and compute `DiffObservation` counters with a bounded line parser.
**Rationale:** The existing core review planner needs summary observations, not full patches. Raw diff parsing avoids introducing provider-specific diff structs into core.

### 3. Explicit config and change-request id

**Choice:** Require `--config` and `--change-request <id>` for retrieval.
**Rationale:** Avoid ambient forge inference and keep token resolution explicit only after config/id validation.

## Risks / Trade-offs

- Raw diff parsing is conservative and may under-model provider-specific inline positions; inline provider thread metadata remains out of scope.
- Check-summary retrieval is deferred unless Forgejo/Gitea response metadata is explicit enough for bounded neutral modeling.
