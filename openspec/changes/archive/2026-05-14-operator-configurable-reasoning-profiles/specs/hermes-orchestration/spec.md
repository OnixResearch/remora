## MODIFIED Requirements

### Requirement: Nickel Operator Policy [r[hermes-orchestration.nickel-policy]]

The system MUST support repo-local Nickel policy for external operator configuration while preserving Rust validation for core invariants and untrusted Hermes outputs; Nickel-authored human fixture policy MUST be freshness-checked against generated JSON before shell execution. Reasoning route profiles MUST be operator-configurable data rather than Rust-only built-in behavior when they affect production schedule execution.

#### Scenario: Operator-configured reasoning profile catalog [r[hermes-orchestration.nickel-policy.scenario.reasoning-profile-catalog]]

- GIVEN an operator config declares named reasoning profiles with bounded CLI, binary, model, provider, toolsets, timeout, environment, and isolated-home settings
- WHEN `review-schedule` resolves a top-level or per-repository reasoning policy with a `profile` or `fallbacks[]`
- THEN Changebot MUST resolve those names from the config catalog before provider token lookup or reasoning process execution
- AND unsupported profile names MUST fail config validation before side effects

#### Scenario: Qwen profile can be primary or fallback [r[hermes-orchestration.nickel-policy.scenario.qwen-primary-or-fallback]]

- GIVEN the catalog contains a Qwen Clankers profile with isolated home and bounded `OLLAMA_HOST`
- WHEN an operator selects it as the primary `reasoning.profile`
- THEN schedule artifacts MUST report the selected Qwen model as the primary attempt when reasoning executes
- WHEN an operator selects it in `fallbacks[]`
- THEN schedule artifacts MUST continue to distinguish configured fallbacks from attempted fallback evidence

#### Scenario: Token-free fake profiles cover reasoning artifacts [r[hermes-orchestration.nickel-policy.scenario.fake-profile-smoke]]

- GIVEN a local fake reasoning profile is selected from the catalog
- WHEN schedule execute mode runs with no real provider credentials
- THEN tests or Nix smokes MUST verify accepted, nonzero, timeout, and invalid-response artifact shapes without invoking Codex, Qwen, GitHub, or publication effects
