## Context

Changebot already has strong Rust unit coverage and OpenSpec validation, but the audit found classes of issues that those gates did not catch. Some findings are known debt that cannot be fixed in the first gate slice without larger refactors. The dogfood gate should therefore make the debt visible and bounded immediately, while failing on regression or new untriaged occurrences.

## Goals / Non-Goals

**Goals:**
- Add deterministic checks for high-risk shell/reasoning/CLI patterns.
- Keep current findings visible as explicit baseline debt.
- Make the gate cheap enough for `nix flake check` and local dogfood runs.
- Use black-box process-level CLI checks where unit tests can miss operator-visible behavior.

**Non-Goals:**
- Fix every audited finding in this slice.
- Replace deeper security review tools such as Semgrep, Vericoder, or Tiger Style.
- Treat the debt baseline as acceptance that the issues are safe.

## Decisions

### 1. Baseline-bounded static dogfood checker

**Choice:** Add a repo-local checker that emits structured findings and compares counts against a tracked baseline.

**Rationale:** A failing unbaselined gate would block every unrelated commit until all existing debt is fixed. A count-bounded baseline catches regressions immediately while making current debt explicit.

**Alternative:** Only add documentation or TODOs. Rejected because it would not dogfood future changes.

**Implementation:** The checker scans tracked source files for narrowly-scoped patterns: prompt-in-argv, predictable tempdir output paths, `wait_with_output`, shell `sh -c` check execution, plaintext credentialed provider URL acceptance, silent unknown-option risk markers, fixed tempdir tests, large module budgets, and pipeline resume freshness heuristics. It also optionally ingests bounded `changebot.tigerstyle-findings.v1`, `changebot.external-analysis.v1`, and external-analysis import report artifacts so non-local analyzer observations become ordinary baseline-enforced dogfood findings.

### 2. Black-box CLI UX smoke

**Choice:** Include process-level checks for `--help`, `--version`, nested command help, and unknown option rejection.

**Rationale:** Unit tests around `run_cli` miss executable packaging, exit code, stdout/stderr, and operator-visible discoverability.

**Alternative:** Continue testing private helpers only. Rejected because the audit specifically found poor process UX.

### 3. Nix check integration

**Choice:** Wire the checker as a flake check.

**Rationale:** Dogfood review must run with the same local-first CI surface as existing fmt/test/clippy checks.

**Alternative:** Leave the checker as an optional script. Rejected because optional dogfood is easy to skip.

## Risks / Trade-offs

**Baseline staleness** → The checker reports baseline debt counts and fails on increases; remediation commits should lower or remove the relevant baseline count.

**Pattern false positives** → Rules are intentionally narrow and path-scoped. Future broadening should happen through focused rule additions with negative fixtures.

**Python in Nix gate** → This is acceptable for a repository-local checker; no runtime dependency is added to Changebot.
