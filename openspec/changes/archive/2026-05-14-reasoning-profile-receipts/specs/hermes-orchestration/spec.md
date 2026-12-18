## ADDED Requirements

### Requirement: Schedule receipts expose reasoning profile routing [r[hermes-orchestration.reasoning-profile-receipts]]

`review-schedule` rollup, summarize, and status receipts MUST expose bounded aggregate reasoning profile evidence so operators can audit primary/fallback routing without opening raw per-run artifacts.

#### Scenario: Configured profile routes are visible

- GIVEN a schedule run selects a named primary reasoning profile and configured fallback profile list
- WHEN Changebot writes rollup, summarize, or status JSON receipts
- THEN the receipt MUST include bounded counts for selected primary profiles and configured fallback profiles
- AND profile identifiers MUST be stable operator config identifiers or a neutral inline-route label when no named profile is configured

#### Scenario: Accepted and failed attempt profiles are visible

- GIVEN reasoning execution records bounded attempt evidence for primary and fallback attempts
- WHEN Changebot writes rollup, summarize, or status JSON receipts
- THEN the receipt MUST include bounded counts for accepted attempt profiles
- AND it MUST include bounded counts for failed attempted profiles with stable profile identifiers
- AND it MUST NOT include prompts, provider credentials, raw provider payloads, unbounded stdout, or unbounded stderr
