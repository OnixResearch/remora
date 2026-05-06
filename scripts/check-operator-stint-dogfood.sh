#!/usr/bin/env bash
set -euo pipefail

ROOT=${ROOT:-$(pwd)}
OUT_DIR=${OUT_DIR:-$PWD/operator-stint-dogfood}
CHANGEBOT_BIN=${CHANGEBOT_BIN:-changebot}
OWNER=${OWNER:-local}
REPO_NAME=${REPO_NAME:-changebot}
BRANCH=${BRANCH:-main}
HEAD_REF=${HEAD_REF:-dogfood-source}

if git -C "$ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  BRANCH=$(git -C "$ROOT" branch --show-current || printf '%s' "$BRANCH")
  HEAD_REF=$(git -C "$ROOT" rev-parse HEAD || printf '%s' "$HEAD_REF")
  OWNER=${OWNER:-local}
fi

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR/operator-state" "$OUT_DIR/schedule-state"

SAMPLE_JSON="$OUT_DIR/operator-stint-input.json"
SCHEDULE_CONFIG_SOURCE=${SCHEDULE_CONFIG_SOURCE:-$ROOT/config/changebot/dogfood-review-schedule-config.json}
SCHEDULE_CONFIG_JSON="$OUT_DIR/review-schedule-config.json"
SAMPLE_REPORT="$OUT_DIR/operator-stint-sample-report.json"
STINT_REPORT="$OUT_DIR/operator-stint-report.json"
SCHEDULE_REPORT="$OUT_DIR/review-schedule-report.json"
STATUS_JSON="$OUT_DIR/review-schedule-status.json"

"$CHANGEBOT_BIN" operator-stint sample \
  --owner "$OWNER" \
  --repo-name "$REPO_NAME" \
  --branch "$BRANCH" \
  --head-ref "$HEAD_REF" \
  --objective "dogfood operator-stint artifacts from the current Changebot repo state" \
  --verification-command "nix build .#checks.x86_64-linux.dogfood-review-gaps --no-link -L" \
  --next-step "keep operator-stint dogfood green while adding new scheduler/operator evidence" \
  --pushed-remote origin \
  --pushed-ref "$BRANCH" \
  --output "$SAMPLE_JSON" \
  >"$SAMPLE_REPORT"

"$CHANGEBOT_BIN" operator-stint \
  --input "$SAMPLE_JSON" \
  --state-dir "$OUT_DIR/operator-state" \
  --dry-run \
  >"$STINT_REPORT"
cp "$SCHEDULE_CONFIG_SOURCE" "$SCHEDULE_CONFIG_JSON"
"$CHANGEBOT_BIN" config lint \
  --kind review-schedule \
  --profile dogfood-fixture \
  --input "$SCHEDULE_CONFIG_JSON" \
  >"$OUT_DIR/review-schedule-config-lint.json"

"$CHANGEBOT_BIN" review-schedule \
  --config "$SCHEDULE_CONFIG_JSON" \
  --state-dir "$OUT_DIR/schedule-state" \
  --dry-run \
  --observed-at-unix-ms 1 \
  >"$SCHEDULE_REPORT"

"$CHANGEBOT_BIN" review-schedule status \
  --state-dir "$OUT_DIR/schedule-state" \
  --operator-state-dir "$OUT_DIR/operator-state" \
  --fail-on missing_receipts,unverified_delegated_work,dirty_after_mutation,budget_exceeded_mutation_attempt \
  >"$STATUS_JSON"

python - "$OUT_DIR" <<'PY'
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
required = [
    "operator-stint-input.json",
    "operator-stint-sample-report.json",
    "operator-stint-report.json",
    "review-schedule-config.json",
    "review-schedule-config-lint.json",
    "review-schedule-report.json",
    "review-schedule-status.json",
    "operator-state/operator-stint.json",
    "operator-state/repo-resume.json",
    "operator-state/verification-receipts.json",
    "operator-state/delegation-receipts.json",
    "operator-state/post-run-review.json",
    "schedule-state/review-schedule-report.json",
    "schedule-state/review-schedule-rollup.json",
    "schedule-state/review-schedule-index.json",
    "schedule-state/review-schedule-last-status.json",
]
missing = [path for path in required if not (root / path).is_file()]
if missing:
    raise SystemExit(f"missing dogfood artifacts: {missing}")
report = json.loads((root / "review-schedule-report.json").read_text())
config_lint = json.loads((root / "review-schedule-config-lint.json").read_text())
status = json.loads((root / "review-schedule-status.json").read_text())
operator = status.get("operator_status") or {}
checks = {
    "config_lint_status": config_lint.get("status") == "ok",
    "config_lint_kind": config_lint.get("kind") == "review-schedule",
    "schedule_command": report.get("command") == "review-schedule",
    "schedule_mode": report.get("mode") == "dry-run",
    "schedule_run_count": report.get("run_count") == 1,
    "schedule_planned_count": report.get("planned_count") == 1,
    "command": status.get("command") == "review-schedule status",
    "mode": status.get("mode") == "dry-run",
    "health": status.get("health") == "ok",
    "alerting": status.get("alerting") is False,
    "run_count": status.get("run_count") == 1,
    "planned_count": status.get("planned_count") == 1,
    "missing_receipts": operator.get("missing_receipts") is False,
    "dirty_after_mutation": operator.get("dirty_after_mutation") is False,
    "verification_status": operator.get("verification_status") == "success",
    "commit_status": operator.get("commit_status") == "success",
    "push_status": operator.get("push_status") == "success",
}
failed = [name for name, ok in checks.items() if not ok]
if failed:
    raise SystemExit(f"operator dogfood status checks failed: {failed}; status={status!r}")
print(json.dumps({
    "status": "pass",
    "artifact_dir": str(root),
    "mode": status["mode"],
    "health": status["health"],
    "run_count": status["run_count"],
    "planned_count": status["planned_count"],
    "fail_on_selector_count": status["fail_on_selector_count"],
}, sort_keys=True))
PY
