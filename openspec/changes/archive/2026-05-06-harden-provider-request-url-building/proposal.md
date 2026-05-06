## Why

The provider adapters still assemble several credentialed request URLs with hand-written `format!` strings. That leaves duplicated validation logic and lets query parameters such as discovery `base` branches be interpolated without percent-encoding.

## What Changes

- Add a shared std-shell helper for provider API base URL validation, path-segment validation, URL path construction, and bounded query encoding.
- Route GitHub and Forgejo/Gitea request builders through the helper instead of interpolating raw query values.
- Add provider tests proving branch names with query metacharacters are encoded, not injected.

## Impact

- **Files**: `crates/changebot-std/src/provider_http.rs`, provider adapters, OpenSpec architecture spec.
- **APIs**: No public CLI/API change; request URLs become safer and more consistently validated.
- **Testing**: Focused provider tests plus std workspace checks and OpenSpec validation.
