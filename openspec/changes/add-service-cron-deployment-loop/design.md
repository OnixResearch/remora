## Context

Review schedule status, rollups, summaries, failure codes, and dogfood fixture contracts already exist. The missing piece is a clear deployment recipe and validation gate for copied operator examples.

## Goals / Non-Goals

**Goals:** provide cron/systemd examples, stable state layout, alert commands, dry-run safety, and docs discoverability.

**Non-Goals:** always-on daemon implementation, external notification integrations, or ambient credential management.

## Decisions

### 1. Cron first, daemon later

**Choice:** Specify a cron/systemd timer loop around existing commands rather than a new service process.

**Rationale:** Uses current reliable artifacts and minimizes operational complexity.

### 2. Status artifacts are authoritative

**Choice:** Operators and alerts consume JSON/text status outputs derived from state artifacts, not logs.

**Rationale:** Stable fields are easier to monitor and test.

### 3. Examples default to dry-run

**Choice:** Copyable examples avoid provider mutation and credential lookup unless explicitly changed.

**Rationale:** Safe onboarding and CI validation.

## Risks / Trade-offs

**Docs drift** → add checks that example paths, commands, and config keys stay discoverable and lintable.

**Operational ambiguity** → include a one-command morning status and failure-code explanation.
