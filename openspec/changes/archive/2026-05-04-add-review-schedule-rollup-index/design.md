## Context

`review-schedule` writes top-level report and rollup artifacts and prunes retained child run directories. Consumers still need to know which rollup is current without scanning child runs.

## Goals / Non-Goals

**Goals:** bounded current/latest pointers, stable JSON shape, retention-safe discovery, no provider-specific payload leakage.

**Non-Goals:** long-term metrics database, cross-invocation append-only log, provider-specific dashboard rendering, or changing child retention semantics.

## Decisions

### 1. Top-level index artifact

**Choice:** Write `review-schedule-index.json` in the schedule state directory on each run.

**Rationale:** The state directory already contains top-level schedule artifacts. A small overwrite-in-place index lets cron dashboards read one stable path.

**Alternative:** Scan `runs/` or infer from modification times. Rejected because retention and directory traversal make discovery less deterministic.

### 2. Bounded retained history

**Choice:** Include the latest schedule/rollup paths plus a bounded `retained_rollups` list derived from existing top-level artifacts.

**Rationale:** Gives dashboards current pointers and minimal history without unbounded growth.

## Risks / Trade-offs

**Stale pointers** → Write index after report/rollup paths are known and test the paths exist.
**Unbounded history** → Bound retained entries using existing schedule retention limits and explicit `u32` conversions.
