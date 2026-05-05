## Context

The import command and correlation command are intentionally separate: import validates external tool artifacts and writes a summary report, while correlation consumes bounded normalized observations. Dogfood proved the file handoff should tolerate the operator-visible summary report.

## Decisions

### Accept one additional shell-side input shape

**Choice:** In the std radar artifact reader, first try to parse each configured external-analysis path as a normalized `ExternalAnalysisArtifact`; if that fails only because the JSON shape is an import report, parse it as `ExternalAnalysisArtifactsReport` and load the report's bounded `input.artifact_paths`.

**Rationale:** This keeps `changebot-core` unchanged and preserves direct artifact validation.

**Rejected:** Adding a separate CLI flag such as `external_analysis_reports`; it would make operator configs noisier and still require users to remember the distinction.

### Report-only authority remains unchanged

Imported observations continue to produce only advisory external correlations. Summary reports do not grant new mutation, publication, or gate authority.

## Validation Plan

- Unit test direct normalized artifact input still works.
- Unit test `external-analysis-report.json` input resolves referenced artifacts and correlates by span/digest/source id.
- Unit test malformed/unsupported external-analysis report inputs fail closed.
- Live CLI smoke runs `external-analysis` then passes its `external-analysis-report.json` to `radar-correlate`.
