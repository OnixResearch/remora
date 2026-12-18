# Review-product dashboard discovery fixture

This fixture shows how an operator dashboard can discover Remora review-product artifacts without hardcoding repository paths.

## Inputs

- `review-product-dashboard-discovery-config.json` — token-free operator config with publication disabled.
- `review-product-dashboard-discovery-input.json` — saved review input for the Remora repository.
- `review-product-dashboard-discovery.json` — the dashboard-facing contract map.

## Discovery flow

```bash
OUT_DIR=target/review-product-dashboard-discovery   scripts/check-review-product-dashboard-discovery.sh
```

The check runs:

1. `remora review-orchestrate --config ... --input ... --state-dir <state>`.
2. `remora review-product-template`.
3. `nickel export config/remora/review-product-template.ncl --field manifest`.
4. `remora review-product summarize --state-dir <state>`.
5. A bounded consumer validation that reads only:
   - `review-orchestration-report.json`
   - the `review_product_report_path` receipt field
   - the `review_product_template_path` receipt field
   - the `remora review-product-template` receipt
   - the Nickel `contract_authority`, `summary_contract`, and `dashboard_inputs` manifest fields
   - the `remora.review-product-summary.v1` health receipt

A dashboard should treat `review_product_template_path` as a discovery pointer to the Nickel-authored artifact contract, and `review_product_report_path` as the entrypoint for concrete state artifacts from a review run.
It can use the Nickel-declared summary receipt contract as the mergeable dashboard policy and the concrete Rust summary receipt as the fast health check before deciding whether to load individual product artifacts. Do not add a parallel JSON Schema contract for these dashboard/review-product surfaces; add future external contract fields to the Nickel manifest and keep this check as the guardrail.
