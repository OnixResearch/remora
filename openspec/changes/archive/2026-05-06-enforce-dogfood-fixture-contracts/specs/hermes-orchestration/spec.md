## MODIFIED Requirements

### Requirement: Nickel Operator Policy [r[hermes-orchestration.nickel-policy]]

The system MUST support repo-local Nickel policy for external operator configuration while preserving Rust validation for core invariants and untrusted Hermes outputs; Nickel-authored human fixture policy MUST be freshness-checked against generated JSON before shell execution.

#### Scenario: Nickel-authored dogfood fixture exports runtime policy [r[hermes-orchestration.nickel-policy.scenario.dogfood-fixture-export]]

- GIVEN a Nickel-authored dogfood review-schedule fixture with explicit fixture contracts and defaults
- WHEN the fixture is exported to JSON
- THEN the exported JSON MUST be byte-for-byte freshness checked against the checked-in dogfood fixture or the check MUST fail with a bounded diff
- AND the exported JSON MUST still pass Rust `config lint` before being used by scheduler or operator-stint dogfood commands

#### Scenario: Dogfood fixture contracts do not enter deterministic core [r[hermes-orchestration.nickel-policy.scenario.dogfood-fixture-core-boundary]]

- GIVEN Nickel contracts validate human-authored dogfood fixture policy
- WHEN `review-schedule` or `operator-stint` consumes the exported JSON
- THEN Nickel MUST remain outside `changebot-core` and the runtime path MUST use Rust-owned bounded DTO validation before effects are planned or shell-side commands run
- AND Nickel MUST NOT validate untrusted reasoning responses, cryptographic material, provider tokens, raw provider payloads, or hot-path deterministic core invariants
