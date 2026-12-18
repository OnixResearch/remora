## Context

`pipeline run` produces a bounded JSON `PipelineRunReport` and may also produce a derived JUnit XML artifact. CI can ingest JUnit, but human operators still need a quick summary for local terminals, cron logs, and handoff packets.

## Goals

- Summarize the authoritative JSON receipt without re-running stages.
- Support `--format text` for terminal/cron readability and `--format json` for downstream automation.
- Keep output bounded and avoid including full diagnostics or raw artifact contents.
- Return nonzero when the summarized run status is not `ok`, so the command can be used as a lightweight gate.

## Non-Goals

- Parsing JUnit XML as source of truth.
- Changing `pipeline run`, lint, resume, or execution semantics.
- Reading stage report artifacts or performing freshness validation.
- Adding SARIF/dashboard exports.

## Decisions

### 1. JSON receipt remains source of truth

**Choice:** `pipeline summarize` reads `--input <pipeline-run-report.json>` as `PipelineRunReport`.

**Rationale:** The JSON receipt has the complete structured stage status and diagnostics. JUnit is a CI adapter derived from it and should not become a second authority.

### 2. Summary DTO plus text renderer

**Choice:** Build a bounded `PipelineRunSummary` DTO and render text from that DTO.

**Rationale:** This gives stable machine-readable output and a small human view without duplicating parsing logic.

### 3. Read-only nonzero gate

**Choice:** Return nonzero after writing/printing the summary when the input report status is not `ok`.

**Rationale:** Operators can use the command in cron/CI scripts as a cheap gate while still receiving the summary artifact.

## Risks / Trade-offs

- **Output drift:** Tests assert both JSON fields and text snippets.
- **Over-disclosure:** Text includes bounded status/path counts and stage lines only, not raw diagnostic blobs.
- **False authority:** Docs state summarize reads the JSON receipt and does not validate stage artifact freshness.
