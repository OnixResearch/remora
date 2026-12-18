## Context

GitHub and Forgejo/Gitea adapters build URLs in parallel with nearly identical base URL and path segment checks. Path-like values are mostly fail-closed, but list/discovery URLs interpolate `base_branch` into query strings directly even though branch names can legally contain characters such as `/`, `&`, and `=`.

## Decisions

### 1. Shared shell-local URL helper

**Choice:** Add `changebot-std::provider_http` as an internal module with common API-base validation, path-segment validation, path joining, and percent-encoded query construction.

**Rationale:** This removes duplicated provider validation without pulling provider concerns into `changebot-core`; HTTP URL assembly is shell I/O preparation.

**Rejected:** Adding a full URL crate dependency. The current surface only needs bounded path joining and query-value percent encoding, so a small helper keeps the slice narrow.

### 2. Encode dynamic query values

**Choice:** Query values are percent-encoded byte-wise, preserving only RFC3986 unreserved bytes. Query strings are built from validated static parameter names and encoded dynamic values.

**Rationale:** Branch names with `&`, `=`, spaces, or `/` must not create extra parameters or malformed requests.

## Risks / Trade-offs

- The helper intentionally still rejects path-segment metacharacters rather than percent-encoding path segments. This preserves existing fail-closed behavior for owner/repository/change-request identifiers and avoids silently changing provider path semantics.
- A broader provider abstraction refactor remains out of scope; this slice targets the high-risk URL/query seam first.
