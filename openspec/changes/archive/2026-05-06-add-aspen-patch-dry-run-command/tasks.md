     1|## Phase 1: Command and fixtures
     2|
     3|- [x] [serial] Create OpenSpec baseline for token-free Aspen Patch dry-run command.
     4|- [x] [serial] Add `aspen-patch-dry-run` CLI input/output DTOs and command wiring.
     5|- [x] [parallel] Add checked-in sample input and operator docs.
     6|- [x] [parallel] Add CLI tests and token-free smoke harness.
     7|- [x] [depends:command] Add Nix check for the Aspen Patch dry-run smoke.
     8|
     9|## Phase 2: Verification and archive
    10|
    11|- [x] [serial] Run focused Rust, live CLI, OpenSpec, whitespace, and Nix verification.
    12|- [x] [serial] Archive the completed change and validate canonical specs.
    13|