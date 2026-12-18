## Context

Review-product dashboard discovery and pipeline Nickel checks exist as separate rails. The next value is integrated evidence that a dashboard/operator can rely on the combined contract story from saved fixtures.

## Goals / Non-Goals

**Goals:**
- Join existing checks into a small dogfood evidence flow.
- Persist a concise receipt with paths/schema/authority/status fields.
- Keep the flow token-free and deterministic.

**Non-Goals:**
- Live GitLab/GitHub/Gitea dogfooding.
- Running external reasoning backends.
- Parsing every review-product or pipeline artifact body in dashboards.

## Decisions

### 1. Compose existing checks before adding new runtime behavior

**Choice:** Build on `check-review-product-dashboard-discovery.sh` and `check-nickel-pipeline-configs.sh`, adding a small receipt writer if needed.

**Rationale:** Both checks already own their respective drift assertions. The chain should prove integration without duplicating validation logic.

**Alternative:** Create a new monolithic dashboard validator. Rejected due to drift risk.

## Risks / Trade-offs

**Slow checks** → Keep this as an optional focused check if full flake time becomes too high.

**Overlapping evidence** → Receipt should summarize paths and status only, leaving detailed validation to source checks.
