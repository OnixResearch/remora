## MODIFIED Requirements

### Requirement: Scheduled Review Iteration [r[code-review.scheduled-review-iteration]]

The system MUST provide a scheduler-friendly review iteration entrypoint that processes an explicit bounded operator-configured list of repositories and change requests, MAY expand that list from explicitly enabled provider open-change-request discovery without inferring ambient forge state, and MUST support a stricter dogfood fixture validation profile for local no-side-effect scheduler/operator status dogfood.

#### Scenario: Dogfood fixture contract rejects unsafe schedule config [r[code-review.scheduled-review-iteration.scenario.dogfood-fixture-contract]]

- GIVEN a review-schedule config selected for operator-stint dogfood fixture validation
- WHEN `changebot config lint --kind review-schedule --profile dogfood-fixture --input <config>` runs
- THEN the CLI MUST reject configs that enable publication, provider discovery, real-looking token environment names, over-limit repository or change-request counts, invalid run or retention bounds, or missing dry-run-safe provider settings
- AND the CLI MUST return bounded structured diagnostics with stable machine-readable codes before provider token lookup, provider calls, reasoning process execution, or schedule execution

#### Scenario: Dogfood shell lints alternate fixture before schedule execution [r[code-review.scheduled-review-iteration.scenario.dogfood-shell-contract-preflight]]

- GIVEN `scripts/check-operator-stint-dogfood.sh` is run with the default fixture or an explicit `SCHEDULE_CONFIG_SOURCE`
- WHEN the script copies the fixture into its output artifact directory
- THEN it MUST run the dogfood fixture config-lint profile against the copied config before invoking `review-schedule`
- AND if lint fails it MUST fail before normal schedule report, rollup, index, or last-status artifacts are created

#### Scenario: Dogfood fixture gate proves source, runtime, shell, and docs stay aligned [r[code-review.scheduled-review-iteration.scenario.dogfood-fixture-nix-gate]]

- GIVEN the repository exposes a Nix dogfood fixture contract check
- WHEN the check runs
- THEN it MUST typecheck the Nickel fixture source, verify checked-in JSON freshness against Nickel export, run Rust dogfood fixture lint, run the operator-stint dogfood script, and assert operator docs name the fixture/script/override surface
- AND the check MUST fail when any one of those source-of-truth, runtime-contract, shell-execution, or documentation surfaces drifts
