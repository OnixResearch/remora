## MODIFIED Requirements

### Requirement: Functional Core Boundary [r[architecture.functional-core-boundary]]

`changebot-core` MUST contain deterministic domain types and planning functions only. It MUST NOT perform filesystem, network, Git, forge API, scheduler, wall-clock, package-manager, static-analysis scanner, clone-detection tool, artifact file reading, or Hermes/reasoning operations.

#### Scenario: Radar source artifacts are normalized before core use [r[architecture.functional-core-boundary.scenario.radar-artifacts-normalized]]

- GIVEN existing extraction-radar and Tiger Style quality-radar JSON artifacts exist under operator-provided paths
- WHEN Changebot evaluates radar-correlation priority
- THEN the shell MUST validate schema versions, artifact bounds, source paths, and bounded observation shapes before passing correlation inputs into core ranking
- AND the core MUST NOT read artifact files, traverse repositories, invoke scanners, parse raw scanner payloads, or inspect source text directly

### Requirement: Tiger Style Bounds [r[architecture.tigerstyle-bounds]]

Every run MUST apply explicit bounds for repositories, manifests, dependency candidates, update batches, review files, review hunks, review comments, retries, repair attempts, release-note context, CI log context, generated diff size, queued change requests, scanner files, clone clusters, code regions, snippet bytes, candidate count, reasoning candidates, source radar artifacts, radar-correlation overlaps, and per-candidate quality findings.

#### Scenario: Correlation bound violation fails closed [r[architecture.tigerstyle-bounds.scenario.correlation-bound-violation]]

- GIVEN radar correlation receives more source artifacts, candidates, findings, overlaps, or dashboard items than the configured maximum
- WHEN correlation inputs are validated or ranked
- THEN Changebot MUST return a structured bound violation or explicit truncation marker according to policy
- AND it MUST NOT produce unbounded shell effects, unbounded reports, or unbounded reasoning requests
