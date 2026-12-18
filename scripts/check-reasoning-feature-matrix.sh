#!/usr/bin/env bash
set -euo pipefail

ROOT=${ROOT:-$(pwd)}
REMORA_BIN=${REMORA_BIN:-remora}
OUT_DIR=${OUT_DIR:-$PWD/reasoning-feature-matrix}
REQUEST_JSON="$OUT_DIR/reasoning-request.json"
DEFAULT_REPORT="$OUT_DIR/default-clankers-dry-run.json"
NO_FEATURE_LOG="$OUT_DIR/no-features-check.log"
ALL_FEATURES_LOG="$OUT_DIR/all-features-check.log"

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"

cat >"$REQUEST_JSON" <<'JSON'
{
  "purpose": "AssessUpdateRisk",
  "prompt": "Assess a low-risk self-dogfood configuration change.",
  "context": "Feature matrix smoke request for Remora reasoning profile defaults.",
  "response_schema": "RiskAssessment",
  "max_context_bytes": 1024,
  "max_attempts": 1
}
JSON

"$REMORA_BIN" hermes --request "$REQUEST_JSON" --dry-run >"$DEFAULT_REPORT"
python - "$DEFAULT_REPORT" <<'PY'
import json
import pathlib
import sys
report = json.loads(pathlib.Path(sys.argv[1]).read_text())
if report.get("command") != "clankers" or report.get("mode") != "dry-run":
    raise SystemExit(f"default reasoning profile was not clankers dry-run: {report!r}")
PY

(
  cd "$ROOT"
  export CARGO_TARGET_DIR="$OUT_DIR/cargo-target"
  cargo check -p remora --no-default-features >"$NO_FEATURE_LOG" 2>&1
  cargo check -p remora --all-features >"$ALL_FEATURES_LOG" 2>&1
)

python - "$OUT_DIR" <<'PY'
import json
import pathlib
import sys
out = pathlib.Path(sys.argv[1])
print(json.dumps({
    "status": "pass",
    "artifact_dir": str(out),
    "default_profile": json.loads((out / "default-clankers-dry-run.json").read_text())["command"],
    "checks": [
        "cargo check -p remora --no-default-features",
        "cargo check -p remora --all-features",
    ],
}, sort_keys=True))
PY
