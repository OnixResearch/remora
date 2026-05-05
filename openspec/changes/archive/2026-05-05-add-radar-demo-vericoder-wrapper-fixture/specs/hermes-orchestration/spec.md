## MODIFIED Requirements

### Requirement: External analysis adapter orchestration [r[hermes-orchestration.external-analysis-adapter-orchestration]]

Changebot MUST expose scheduler-friendly shell/CLI orchestration for importing configured external analysis tool artifacts under explicit input and state paths, producing bounded reports without stdout scraping or ambient checkout discovery.

#### Scenario: Radar demo exercises captured Vericoder wrapper [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.radar-demo-vericoder-wrapper]]

- GIVEN an operator requests a radar demo fixture with Vericoder-wrapper external evidence
- WHEN Changebot writes or runs the fixture
- THEN it MUST create an explicit captured `vericoder.trajectory-record.v1` fixture, wrapper output path, wrapper report path, and downstream external-analysis/radar configs
- AND `--run` MUST execute the wrapper helper before importing external-analysis artifacts and correlating radar evidence
- AND the demo MUST NOT invoke Vericoder, inspect ambient repositories, mutate repositories, publish forge comments, create branches, mark gates passed, or require credentials
