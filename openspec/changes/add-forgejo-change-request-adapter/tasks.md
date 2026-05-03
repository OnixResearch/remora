## Phase 1: Specification Foundation

- [x] Add OpenSpec proposal, design, delta specs, and task plan for the first real Forgejo/Gitea ChangeRequest publishing adapter.
- [x] Validate and commit the OpenSpec baseline.

## Phase 2: Adapter Core

- [x] Add shell-local Forgejo/Gitea adapter configuration types and validation for API base URL, owner/repository, base branch, head branch, token source, and enabled publication modes. Covers `r[forge-integration.forgejo-change-request-adapter]`.
- [x] Add a bounded HTTP transport seam and Forgejo/Gitea request/response mapping tests without live network access. Covers `r[forge-integration.forgejo-change-request-adapter.scenario.maps-draft]`.
- [x] Implement `ForgeClient::open_change_request` for the Forgejo/Gitea adapter using neutral `ChangeRequestDraft` input and neutral `ChangeRequestResult` output.
- [x] Add invalid-path tests for missing credentials, malformed provider responses, overlarge error bodies, non-success statuses, unsupported draft mode, and secret redaction. Covers `r[forge-integration.provider-publication-safety]`.

## Phase 3: CLI / Policy Wiring

- [x] Extend repo-local Nickel/runtime policy and CLI validation for explicit provider selection and publication enablement without ambient defaults. Covers `r[forge-integration.provider-publication-safety.scenario.explicit-enablement]`.
- [ ] Wire guarded execution reports with prepared ChangeRequest draft evidence into an explicit publish path that refuses missing checks or missing commit evidence. Covers `r[dependency-updates.publish-prepared-change-request]`.
- [ ] Update operator docs with Forgejo/Gitea configuration, dry-run-first guidance, and secret handling constraints.

## Phase 4: Verification

- [ ] Run `openspec validate add-forgejo-change-request-adapter --json`.
- [ ] Run `nix develop -c cargo fmt --all`.
- [ ] Run `nix develop -c cargo test -p changebot-std`.
- [ ] Run `nix develop -c cargo test -p changebot`.
- [ ] Run `nix develop -c cargo check --workspace --all-targets`.
- [ ] Run `nix develop -c cargo clippy --workspace --all-targets -- -D warnings`.
- [ ] Run `nix develop -c cargo nextest run --workspace`.
- [ ] Run `nix flake check -L`.
