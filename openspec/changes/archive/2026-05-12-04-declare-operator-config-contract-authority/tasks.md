## Phase 1: Authority shape

- [x] [serial] Inspect current default operator Nickel export and choose embedded metadata versus adjacent manifest with minimal runtime churn.
- [x] [depends:authority-shape] Add Nickel-authored operator contract-authority metadata with Nickel-only/no-JSON-Schema policy.

## Phase 2: Runtime/check validation

- [x] [depends:authority-shape] Add Rust or script validation for valid and invalid operator authority handoff.
- [x] [parallel] Add docs explaining Nickel policy ownership and Rust runtime validation boundaries.
- [x] [depends:validation] Run config lint/export tests, relevant command tests, OpenSpec validation, and diff checks.
