## ADDED Requirements

### Requirement: Aspen CLI Patch Publisher Wrapper [r[aspen-cli-patch-publisher-wrapper]]

Changebot SHALL provide a local publisher wrapper that speaks the `AspenPatchCreateRequest`/`AspenPatchCreateResponse` JSON protocol and delegates Patch COB creation to Aspen's native CLI without storing or printing credentials.

#### Scenario: Wrapper invokes native Aspen patch create [r[aspen-cli-patch-publisher-wrapper.scenario.native-cli]]

- GIVEN a valid Changebot Aspen patch create request with bridge-provided Aspen BLAKE3 base and head ids
- WHEN the wrapper is run as the `aspen-patch-execute` publisher command
- THEN it SHALL invoke Aspen's native `patch create` operation with repository id, title, description, base Aspen id, and head Aspen id
- AND it SHALL emit a bounded Changebot `AspenPatchCreateResponse` JSON object on stdout.

#### Scenario: Wrapper remains secret-free in reports and tests [r[aspen-cli-patch-publisher-wrapper.scenario.secret-free]]

- GIVEN Aspen credentials are provided through operator environment or Aspen CLI configuration
- WHEN the wrapper runs or fails
- THEN it MUST NOT require credential values in command-line arguments, generated fixtures, committed docs, or CI smoke artifacts
- AND diagnostic text SHALL be redacted/truncated before being emitted to Changebot.

#### Scenario: Wrapper does not infer object mappings [r[aspen-cli-patch-publisher-wrapper.scenario.no-mapping-inference]]

- GIVEN the Changebot request includes Git SHA-1 values and corresponding Aspen BLAKE3 values
- WHEN the wrapper prepares the Aspen CLI invocation
- THEN it SHALL use the supplied Aspen BLAKE3 values for Patch COB base/head ids
- AND it MUST NOT compute or guess Git SHA-1 to Aspen BLAKE3 mappings locally.
