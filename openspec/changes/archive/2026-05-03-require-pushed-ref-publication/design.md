## Context

Forgejo/Gitea pull-request creation requires a head branch that the provider can resolve. Changebot has evidence when its guarded apply path explicitly pushed `refs/heads/<branch>`, but the publish path currently treats that evidence as optional.

## Goals / Non-Goals

**Goals:** fail closed before provider calls when Forgejo/Gitea publication lacks pushed-ref evidence, validate branch/ref/commit consistency, and keep dry-run token-free.

**Non-Goals:** infer or probe remotes, resolve credentials in dry-run, support forks, or make `origin` a default.

## Decisions

### Provider-aware pushed-ref readiness

**Choice:** Add a CLI publication readiness check for Forgejo/Gitea before constructing either dry-run or real forge clients.

**Rationale:** Provider policy is configured in the CLI/operator layer; the provider-neutral publication module should continue validating generic guarded evidence without embedding Forgejo/Gitea-specific branch existence rules.

**Alternative:** Require pushed refs for every provider-neutral publication. Rejected because future providers may support branch creation, patch series, or alternate publication mechanisms.

**Implementation:** Validate each prepared draft has `pushed_ref == refs/heads/<draft.branch_name>`, the prepared commit has matching pushed-ref evidence, and `publication.forgejo.head_branch` equals the prepared draft branch before token resolution/provider calls.

## Risks / Trade-offs

**Operators who pre-push manually are blocked** → Intentional fail-closed behavior until Changebot records explicit evidence for external pre-push/import flows.

**Dry-run becomes stricter** → This is desirable because dry-run is the scheduler-safe readiness gate.
