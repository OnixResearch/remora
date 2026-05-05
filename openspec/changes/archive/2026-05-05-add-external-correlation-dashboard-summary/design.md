## Context

`build_radar_correlation_from_artifacts` currently computes external-analysis correlations in the std shell after reading bounded external artifacts. The full report includes each correlation, but the dashboard only reflects extraction/Tiger Style overlap counts.

## Goals

- Show which external tool kinds contributed report-only evidence without parsing detailed correlation arrays.
- Keep dashboard fields bounded, deterministic, and safe for cron/status consumers.
- Preserve existing default behavior when no external-analysis sources are configured.

## Non-Goals

- No direct external tool invocation.
- No gate/ranking changes based on external-analysis evidence.
- No raw snippets, transcripts, provider payloads, ambient absolute paths, or credentials in dashboards.

## Decisions

### Extend the existing dashboard DTO

**Choice:** add external summary fields to `RadarCorrelationDashboard` rather than create a second dashboard artifact.

**Rationale:** operators already consume `radar-correlation-dashboard.json`; keeping one artifact avoids another path/config surface.

### Populate in the std artifact builder

**Choice:** core dashboard construction defaults external fields to zero/empty, while `changebot-std` enriches them from validated external correlations.

**Rationale:** external-analysis artifact reading/correlation is shell-side I/O; the core model remains deterministic and side-effect-free.

### Bounded aggregate lists

**Choice:** aggregate by tool kind and match reason using the existing `max_aggregates` bound and reuse the dashboard candidate-id bound for external top ids.

**Rationale:** this gives stable operator summaries without unbounded report expansion.
