#!/usr/bin/env bash
set -euo pipefail

ROOT=${ROOT:-$(pwd)}
OUT_DIR=${OUT_DIR:-$PWD/changebot-self-github-schedule}
CHANGEBOT_BIN=${CHANGEBOT_BIN:-changebot}

SOURCE_NCL="$ROOT/config/changebot/changebot-self-github-review-schedule-config.ncl"
FIXTURE_JSON="$ROOT/config/changebot/changebot-self-github-review-schedule-config.json"
DOC_PATH="$ROOT/docs/examples/changebot-self-github-review-schedule.md"
EXPORT_JSON="$OUT_DIR/changebot-self-github-review-schedule-config.export.json"
LINT_REPORT="$OUT_DIR/changebot-self-github-config-lint.json"
SCHEDULE_STATE="$OUT_DIR/schedule-state"
STATUS_TEXT="$OUT_DIR/review-schedule-status.txt"

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"

nickel typecheck "$SOURCE_NCL"
nickel export "$SOURCE_NCL" >"$EXPORT_JSON"
diff -u "$FIXTURE_JSON" "$EXPORT_JSON"

"$CHANGEBOT_BIN" config lint \
  --kind review-schedule \
  --input "$FIXTURE_JSON" \
  --output "$LINT_REPORT" \
  >/dev/null

"$CHANGEBOT_BIN" review-schedule \
  --config "$FIXTURE_JSON" \
  --state-dir "$SCHEDULE_STATE" \
  --dry-run \
  >/dev/null

"$CHANGEBOT_BIN" review-schedule status \
  --config "$FIXTURE_JSON" \
  --state-dir "$SCHEDULE_STATE" \
  --format text \
  >"$STATUS_TEXT"

python - "$LINT_REPORT" "$SCHEDULE_STATE" "$STATUS_TEXT" "$DOC_PATH" <<'PY'
import json
import pathlib
import sys
lint = json.loads(pathlib.Path(sys.argv[1]).read_text())
state = pathlib.Path(sys.argv[2])
status_text = pathlib.Path(sys.argv[3]).read_text()
doc = pathlib.Path(sys.argv[4]).read_text()
if lint.get("status") != "ok" or lint.get("diagnostic_count") != 0:
    raise SystemExit(f"self GitHub schedule lint did not pass cleanly: {lint!r}")
for name in ["review-schedule-report.json", "review-schedule-rollup.json", "review-schedule-index.json"]:
    if not (state / name).exists():
        raise SystemExit(f"missing schedule artifact {name}")
required_doc = [
    "config/changebot/changebot-self-github-review-schedule-config.ncl",
    "config/changebot/changebot-self-github-review-schedule-config.json",
    "CHANGEBOT_GITHUB_TOKEN",
    "--hermes-dry-run",
    "publication.enabled = false",
]
missing = [item for item in required_doc if item not in doc]
if missing:
    raise SystemExit(f"self GitHub dogfood docs missing references: {missing}")
if "status" not in status_text.lower():
    raise SystemExit(f"status output looked malformed: {status_text!r}")
print(json.dumps({
    "status": "pass",
    "artifact_dir": str(state),
    "lint_status": lint["status"],
    "source": "config/changebot/changebot-self-github-review-schedule-config.ncl",
    "fixture": "config/changebot/changebot-self-github-review-schedule-config.json",
}, sort_keys=True))
PY
