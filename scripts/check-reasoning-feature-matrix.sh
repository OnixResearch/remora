#!/usr/bin/env bash
set -euo pipefail

ROOT=${ROOT:-$(pwd)}
CHANGEBOT_BIN=${CHANGEBOT_BIN:-changebot}
OUT_DIR=${OUT_DIR:-$PWD/reasoning-feature-matrix}
REQUEST_JSON="$OUT_DIR/reasoning-request.json"
DEFAULT_REPORT="$OUT_DIR/default-clankers-dry-run.json"
HERMES_REPORT="$OUT_DIR/hermes-only-dry-run.json"
NO_FEATURE_LOG="$OUT_DIR/no-features-check.log"
HERMES_CHECK_LOG="$OUT_DIR/hermes-only-check.log"
ALL_FEATURES_LOG="$OUT_DIR/all-features-check.log"

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"

cat >"$REQUEST_JSON" <<'JSON'
{
  "purpose": "AssessUpdateRisk",
  "prompt": "Assess a low-risk self-dogfood configuration change.",
  "context": "Feature matrix smoke request for Changebot reasoning profile defaults.",
  "response_schema": "RiskAssessment",
  "max_context_bytes": 1024,
  "max_attempts": 1
}
JSON

"$CHANGEBOT_BIN" hermes --request "$REQUEST_JSON" --dry-run >"$DEFAULT_REPORT"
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
  cargo check -p changebot --no-default-features >"$NO_FEATURE_LOG" 2>&1
  cargo check -p changebot --no-default-features --features hermes >"$HERMES_CHECK_LOG" 2>&1
  cargo check -p changebot --all-features >"$ALL_FEATURES_LOG" 2>&1
  cargo test -p changebot reasoning_cli --features hermes >/dev/null
  cargo test -p changebot-std reasoning_cli_profile_rejects_disabled_clankers_before_spawn --no-default-features --features hermes >/dev/null
)

CARGO_TARGET_DIR="$OUT_DIR/cargo-target" cargo run --manifest-path "$ROOT/Cargo.toml" --no-default-features --features hermes -- \
  hermes --request "$REQUEST_JSON" --dry-run >"$HERMES_REPORT"
python - "$HERMES_REPORT" <<'PY'
import json
import pathlib
import sys
report = json.loads(pathlib.Path(sys.argv[1]).read_text())
if report.get("command") != "hermes" or report.get("mode") != "dry-run":
    raise SystemExit(f"hermes-only reasoning profile was not hermes dry-run: {report!r}")
PY

python - "$OUT_DIR" <<'PY'
import json
import pathlib
import sys
out = pathlib.Path(sys.argv[1])
print(json.dumps({
    "status": "pass",
    "artifact_dir": str(out),
    "default_profile": json.loads((out / "default-clankers-dry-run.json").read_text())["command"],
    "hermes_only_profile": json.loads((out / "hermes-only-dry-run.json").read_text())["command"],
    "checks": [
        "cargo check -p changebot --no-default-features",
        "cargo check -p changebot --no-default-features --features hermes",
        "cargo check -p changebot --all-features",
        "cargo test -p changebot reasoning_cli --features hermes",
        "cargo test -p changebot-std reasoning_cli_profile_rejects_disabled_clankers_before_spawn --no-default-features --features hermes",
    ],
}, sort_keys=True))
PY
