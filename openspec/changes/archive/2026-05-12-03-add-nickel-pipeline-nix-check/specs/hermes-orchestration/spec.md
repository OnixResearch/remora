## ADDED Requirements

### Requirement: Nickel pipeline Nix check [r[hermes-orchestration.nickel-pipeline-nix-check]]

Changebot MUST expose a local/CI Nix check that runs the Nickel pipeline generation and Rust handoff validation without credentials or live provider calls.

#### Scenario: Nix check validates pipeline generation [r[hermes-orchestration.nickel-pipeline-nix-check.scenario.validates-generation]]

- GIVEN the repository flake checks are evaluated for the supported system
- WHEN the Nickel pipeline check runs
- THEN it MUST typecheck the default Nickel pipeline, export the manifest and stage configs, run the bounded Rust pipeline validation flow, and fail on contract-authority drift
- AND it MUST complete without provider credentials, network-only provider calls, or mutable repository operations

#### Scenario: Check artifacts are inspectable [r[hermes-orchestration.nickel-pipeline-nix-check.scenario.inspectable-artifacts]]

- GIVEN the Nix check completes successfully
- WHEN an operator inspects the check output
- THEN the generated manifest, stage configs, run receipt, summary, SARIF, resume report, and aggregate lint report SHOULD be available or reproducible from the documented script invocation

#### Scenario: Remote builder fallback is non-authoritative [r[hermes-orchestration.nickel-pipeline-nix-check.scenario.remote-builder-fallback]]

- GIVEN an optional remote builder is unavailable but Nix can build locally
- WHEN the Nickel pipeline Nix check exits successfully locally
- THEN Changebot documentation and reporting MAY treat the remote builder warning as non-fatal
- AND the check MUST still fail on local script, Nickel, or Rust validation failures
