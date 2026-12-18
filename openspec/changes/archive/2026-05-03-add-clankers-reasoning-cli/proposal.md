## Why

Changebot can already execute bounded `AskHermes` reasoning effects through the Hermes CLI, but operators may want to dogfood a sibling `./clankers` binary for the same validated reasoning boundary. The shell needs explicit, bounded command-shape selection so `./clankers` can be used without changing the deterministic core or trusting model output differently.

## What Changes

- Add an explicit reasoning CLI profile plus a data-driven command-template seam for one-shot invocation shapes.
- Preserve typed JSON request/response validation and fail-closed bounds regardless of the selected binary.
- Document `--binary ./clankers --cli clankers` usage for `changebot hermes`, orchestration, review, and scheduled review stages.

## Impact

- Code: `changebot-std` Hermes shell client and CLI option parsing.
- Docs: operator/configuration docs.
- Testing: focused invocation-shape tests plus existing Hermes/client/review orchestration checks.
