## Context

The wrapper helper accepts explicit `vericoder.trajectory-record.v1` JSON plus digest/repository metadata and writes a bounded `changebot.external-analysis.v1` artifact. The demo fixture already writes extraction, Tiger Style, normalized external-analysis, and radar configs.

## Decisions

### Explicit source mode flag

Use `radar-demo --external-source <normalized|vericoder-wrapper>` and pass the same flag through `pipeline sample`. The default remains `normalized` to preserve existing fixture paths and tests.

### Local raw trajectory fixture

When `vericoder-wrapper` is selected, the fixture writes `fixtures/vericoder-trajectory-record.json` and configures external-analysis to read the generated wrapper output `fixtures/external-analysis-artifact.json`. The wrapper report is written under `state/external/vericoder-wrap-report.json` during `--run`.

### No runtime coupling

The mode calls Changebot's own wrapper helper over an explicit fixture file. It does not spawn Vericoder, inspect ambient repositories, publish, mutate, or grant gate authority.

## Risks

- Drift between synthetic fixture spans and radar candidates: keep line/digest values aligned with the existing demo candidate.
- Operator confusion: README must show that this is a wrapper demo, not Vericoder execution.
