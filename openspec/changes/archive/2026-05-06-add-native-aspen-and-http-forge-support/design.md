## Context

Existing Changebot is intentionally forge-neutral in core, while `changebot-std` owns provider adapters. HTTP providers expose pull-request-like APIs with SHA-1 commit ids and HTTP URLs. Aspen forge exposes Git transport through `git-remote-aspen`, repository identity through `aspen://.../<repo_id>`, and change requests through native COB Patch/Review operations using BLAKE3 object ids. Native support for both means Changebot must not treat “forge provider” and “git remote transport” as the same thing.

## Goals / Non-Goals

**Goals:**
- Make Aspen a first-class provider family next to GitHub/Forgejo/Gitea.
- Preserve existing HTTP provider behavior and config as native, not legacy compatibility.
- Require explicit SHA-1 to BLAKE3 bridge-mapping evidence before Aspen Patch creation.
- Keep `changebot-core` deterministic and provider-neutral.
- Provide token-free local fixtures for Aspen adapter contract tests.

**Non-Goals:**
- No live production Aspen cluster mutation in the first drain.
- No automatic guessing of BLAKE3 commit ids from Git SHA-1 values.
- No migration away from GitHub/Forgejo/Gitea HTTP adapters.
- No Aspen-specific types in core planning logic beyond neutral provider-family/capability descriptors.

## Decisions

### 1. Separate transport kind from provider family

**Choice:** Add config/report semantics for Git transport (`local`, `ssh`, `https`, `aspen-remote-helper`) separately from provider family (`http-api`, `aspen-forge`, `git-only`).

**Rationale:** Aspen can use Git remote-helper transport while publishing native Patch COBs. HTTP providers can use ordinary Git remotes and HTTP APIs. Git-only repositories may use either transport while having no provider publication.

**Alternative:** Add `ForgeKind::Aspen` only and branch on it everywhere. Rejected because it conflates pushed-ref evidence with ChangeRequest publication and would make future non-Aspen remote helpers awkward.

### 2. Aspen adapter starts at the std shell boundary

**Choice:** Implement the first Aspen adapter behind `changebot-std::shell::ForgeClient`, using a bounded CLI/JSON seam or narrow optional library wrapper for Patch COB creation.

**Rationale:** Core remains no-std and provider-neutral. A CLI seam lets Changebot integrate with `../aspen` before Aspen exposes a polished stable Rust API for all publication operations.

**Alternative:** Add a hard workspace/path dependency from Changebot to Aspen immediately. Rejected for the first slice because sibling checkout coupling would make normal Changebot builds depend on Aspen availability.

### 3. SHA-1 to BLAKE3 mapping is required evidence

**Choice:** Aspen publication requires explicit bridge mapping evidence for the base and head commits used in Patch COBs.

**Rationale:** Changebot execution reports currently carry Git SHA-1 commit ids; Aspen Patch COBs need BLAKE3 object ids. Guessing or rehashing locally would be wrong and could publish a patch to the wrong object.

**Alternative:** Store both ids everywhere in core. Rejected for the first slice; use bounded optional mapping evidence on publication/report DTOs so HTTP providers remain unchanged.

### 4. Keep HTTP provider parity tests green

**Choice:** Every native-Aspen slice must include regression coverage proving GitHub/Forgejo/Gitea config/publication paths still validate and do not require Aspen fields.

**Rationale:** “Both native” means Aspen does not become the new primary path and HTTP providers do not become second-class compatibility shims.

## Risks / Trade-offs

**Aspen API instability** → Start with a bounded shell seam and fixture JSON contract, then promote to crate integration only when Aspen’s API is stable enough.

**Object identity confusion** → Fail closed unless mapping evidence names source SHA-1, mapped BLAKE3, object kind, repository id, and provenance.

**Config complexity** → Use provider-family discriminants and clear CLI lint diagnostics rather than overloading existing provider config fields.

**Live cluster confidence gap** → First drain proves local/token-free fixtures; later disposable Aspen dogfood lane exercises a throwaway cluster/repo.

## Validation Plan

- Strict OpenSpec validation for this change.
- Focused unit tests for provider-family/capability validation and mapping evidence bounds.
- Aspen adapter contract fixture that creates a neutral draft result without HTTP credentials.
- Existing GitHub/Forgejo/Gitea publication/review tests remain green.
- CLI config lint examples for HTTP-native, Aspen-native, and Git-only configurations.
- Final broad `nix flake check -L` once implementation and archive are complete.
