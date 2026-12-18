## Phase 1: Provider request mapping

- [x] Add bounded Forgejo/Gitea review comment request builders and response parsers.
- [x] Implement `ForgeClient::post_review_comment` and `ForgeClient::submit_review`.

## Phase 2: Safety and tests

- [x] Add invalid-path tests for capability mismatch, repository mismatch, malformed response, and token-before-send ordering.
- [x] Document the provider comment-thread mapping and inline-review deferral.

## Phase 3: Verification

- [x] Run focused/full checks and archive the OpenSpec change.
