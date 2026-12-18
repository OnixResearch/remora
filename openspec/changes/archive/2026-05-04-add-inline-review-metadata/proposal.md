## Why

Changebot can identify file and line ranges, but provider-backed publication currently falls back to issue-thread comments even when the forge supports inline review comments. Operators need neutral, bounded diff-position metadata so true inline comments can be posted when evidence is present, while preserving safe summary fallback when provider position metadata is absent.

## What Changes

- Add neutral inline-review anchor metadata to review comments and diff observations.
- Resolve deterministic findings to inline anchors only when the observed diff provides matching bounded metadata.
- Teach the GitHub adapter to post inline review comments using explicit commit/path/line/side anchors.
- Keep Forgejo/Gitea on issue-thread fallback until its inline endpoint contract is modeled.

## Impact

- **Core**: review/diff data model gains optional serialized metadata with fail-closed validation.
- **Shell**: GitHub review comment request mapping gains inline endpoint support.
- **Docs/specs**: code-review/forge-integration behavior records inline-or-summary fallback.
- **Testing**: core invalid-path tests and provider request mapping tests cover anchor presence and absence.
