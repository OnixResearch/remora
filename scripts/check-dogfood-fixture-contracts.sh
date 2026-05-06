#!/usr/bin/env bash
set -euo pipefail

ROOT=${ROOT:-$(pwd)}
OUT_DIR=${OUT_DIR:-$PWD/dogfood-fixture-contracts}
CHANGEBOT_BIN=${CHANGEBOT_BIN:-changebot}

SOURCE_NCL="$ROOT/config/changebot/dogfood-review-schedule-config.ncl"
FIXTURE_JSON="$ROOT/config/changebot/dogfood-review-schedule-config.json"
DOC_PATH="$ROOT/docs/operator-policy.md"
EXPORT_JSON="$OUT_DIR/dogfood-review-schedule-config.export.json"
LINT_REPORT="$OUT_DIR/dogfood-review-schedule-config-lint.json"
NEGATIVE_JSON="$OUT_DIR/dogfood-review-schedule-config-negative.json"
NEGATIVE_REPORT="$OUT_DIR/dogfood-review-schedule-config-negative-lint.json"
NEGATIVE_SMOKE_DIR="$OUT_DIR/negative-operator-stint"

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"

nickel typecheck "$SOURCE_NCL"
nickel export "$SOURCE_NCL" >"$EXPORT_JSON"
diff -u "$FIXTURE_JSON" "$EXPORT_JSON"

"$CHANGEBOT_BIN" config lint \
  --kind review-schedule \
  --profile dogfood-fixture \
  --input "$FIXTURE_JSON" \
  --output "$LINT_REPORT" \
  >/dev/null

python - "$FIXTURE_JSON" "$NEGATIVE_JSON" <<'PY'
import json
import pathlib
import sys
source = pathlib.Path(sys.argv[1])
target = pathlib.Path(sys.argv[2])
config = json.loads(source.read_text())
config["publication"]["enabled"] = True
target.write_text(json.dumps(config, indent=2, sort_keys=True) + "\n")
PY

if "$CHANGEBOT_BIN" config lint \
  --kind review-schedule \
  --profile dogfood-fixture \
  --input "$NEGATIVE_JSON" \
  --output "$NEGATIVE_REPORT" \
  >/dev/null 2>&1; then
  echo "expected unsafe dogfood review-schedule fixture to fail contract lint" >&2
  exit 1
fi

if ROOT="$ROOT" \
  OUT_DIR="$NEGATIVE_SMOKE_DIR" \
  CHANGEBOT_BIN="$CHANGEBOT_BIN" \
  SCHEDULE_CONFIG_SOURCE="$NEGATIVE_JSON" \
  "$ROOT/scripts/check-operator-stint-dogfood.sh" \
  >/dev/null 2>&1; then
  echo "expected unsafe SCHEDULE_CONFIG_SOURCE to fail before schedule execution" >&2
  exit 1
fi
if [ -e "$NEGATIVE_SMOKE_DIR/schedule-state/review-schedule-rollup.json" ] || \
   [ -e "$NEGATIVE_SMOKE_DIR/schedule-state/review-schedule-report.json" ]; then
  echo "unsafe SCHEDULE_CONFIG_SOURCE created schedule artifacts before failing" >&2
  exit 1
fi

python - "$DOC_PATH" <<'PY'
import pathlib
import sys
text = pathlib.Path(sys.argv[1]).read_text()
required = [
    "scripts/check-operator-stint-dogfood.sh",
    "config/changebot/dogfood-review-schedule-config.json",
    "config/changebot/dogfood-review-schedule-config.ncl",
    "SCHEDULE_CONFIG_SOURCE",
    "config lint --kind review-schedule --profile dogfood-fixture",
]
missing = [item for item in required if item not in text]
if missing:
    raise SystemExit(f"operator dogfood docs missing contract references: {missing}")
PY

python - "$LINT_REPORT" "$NEGATIVE_REPORT" "$OUT_DIR" <<'PY'
import json
import pathlib
import sys
lint = json.loads(pathlib.Path(sys.argv[1]).read_text())
negative = json.loads(pathlib.Path(sys.argv[2]).read_text())
out_dir = pathlib.Path(sys.argv[3])
if lint.get("status") != "ok" or lint.get("kind") != "review-schedule" or lint.get("diagnostic_count") != 0:
    raise SystemExit(f"dogfood fixture lint did not pass cleanly: {lint!r}")
if negative.get("status") != "error" or negative.get("diagnostic_count", 0) < 1:
    raise SystemExit(f"negative dogfood fixture lint did not report an error: {negative!r}")
print(json.dumps({
    "status": "pass",
    "artifact_dir": str(out_dir),
    "fixture_lint": lint["status"],
    "negative_lint": negative["status"],
    "source": "config/changebot/dogfood-review-schedule-config.ncl",
    "fixture": "config/changebot/dogfood-review-schedule-config.json",
}, sort_keys=True))
PY
