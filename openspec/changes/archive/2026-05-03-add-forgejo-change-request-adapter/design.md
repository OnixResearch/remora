## Context

The archived architecture baseline defines a deterministic `changebot-core`, a side-effecting `changebot-std` shell, neutral `ForgeClient` behavior, guarded isolated update execution, and prepared ChangeRequest draft evidence. The current shell has an in-memory forge contract fixture but no real provider adapter.

## Goals / Non-Goals

**Goals:**

- Prove the neutral ChangeRequest contract with a real Forgejo/Gitea provider mapping.
- Keep provider-specific request/response structs inside `changebot-std`.
- Require explicit credentials and repository/base/head metadata before publishing.
- Preserve bounded publication evidence while redacting secrets.
- Fail closed for unsupported capabilities such as draft mode or inline review comments when the provider/instance cannot support them.

**Non-Goals:**

- Add GitHub as the primary domain model.
- Move publication logic into `changebot-core`.
- Implement every Forgejo/Gitea capability in one slice.
- Publish without guarded isolated execution evidence.
- Add a Hermes plugin.

## Decisions

### 1. Forgejo/Gitea first provider

**Choice:** Implement a Forgejo/Gitea-compatible adapter first.

**Rationale:** It exercises real HTTP publication, supports self-hosted forges, and matches the existing spec scenario for a Forgejo repository update without making GitHub terminology canonical.

**Alternative:** Start with GitHub. Rejected for this slice because the project has repeatedly prioritized forge-neutral design and avoiding GitHub-first assumptions.

### 2. Transport seam before network side effects

**Choice:** Define a small shell-local HTTP transport seam so tests can validate URL, method, headers, redaction, payload shape, status handling, and response parsing without network access.

**Rationale:** The adapter is effectful, but provider mapping must be deterministic and well-covered. A fake transport gives invalid-path coverage for auth absence, 4xx/5xx responses, malformed JSON, oversized responses, and unsupported capability mapping.

**Alternative:** Test against a live Forgejo instance. Rejected for baseline CI because credentials and network availability would make checks non-deterministic.

### 3. Explicit publish enablement

**Choice:** Non-dry-run provider publishing requires explicit adapter configuration, base branch, head branch, repository owner/name, API base URL, token source, and policy enabling publication.

**Rationale:** Changebot already defaults to safe dry-run / isolated execution behavior. Real publication is externally visible and must not happen from ambient defaults.

**Alternative:** Infer publication settings from Git remotes and environment variables. Rejected as too implicit for Tiger Style automation.

### 4. Bounded evidence and redaction

**Choice:** Publication reports may include request route, provider kind, response status, neutral ChangeRequest id/url, and bounded response excerpts, but MUST NOT include authorization tokens or unbounded response bodies.

**Rationale:** Operators need audit evidence while credentials must remain secret.

## Risks / Trade-offs

**Provider API drift** → Keep adapter mapping isolated and covered by request/response fixtures.

**Credential leakage** → Redact tokens at the transport/report boundary and add tests that secret values are absent from errors and evidence.

**Draft support mismatch** → Capability discovery/configuration must fail closed when policy requests draft ChangeRequests but the selected provider or instance cannot create them.

**Publication before verification** → CLI publish path must require existing execution/check evidence or remain blocked.

## Validation Plan

- `openspec validate add-forgejo-change-request-adapter --json` for the change package.
- Unit tests for Forgejo request mapping, response parsing, capability mismatch, missing credentials, bounded error bodies, and redaction.
- CLI tests proving publish mode is rejected without explicit provider config and evidence.
- `nix develop -c cargo test -p changebot-std` and `nix develop -c cargo test -p changebot` for implementation slices.
- Escalate to workspace check/clippy/nextest and `nix flake check -L` before completing the change.
