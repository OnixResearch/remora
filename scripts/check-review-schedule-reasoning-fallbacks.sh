#!/usr/bin/env bash
set -euo pipefail

ROOT=${ROOT:-$(pwd)}
OUT_DIR=${OUT_DIR:-$PWD/review-schedule-reasoning-fallbacks}
REMORA_BIN=${REMORA_BIN:-remora}

SOURCE_CONFIG="$ROOT/config/remora/tile-clankers-review-schedule-config.json"
STATIC_CONFIG="$OUT_DIR/tile-static-review-schedule-config.json"
LINT_REPORT="$OUT_DIR/tile-static-review-schedule-config-lint.json"
SCHEDULE_STATE="$OUT_DIR/schedule-state"

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"

python - "$SOURCE_CONFIG" "$STATIC_CONFIG" <<'PY'
import json
import pathlib
import sys

source = pathlib.Path(sys.argv[1])
output = pathlib.Path(sys.argv[2])
config = json.loads(source.read_text())
repository = config["schedule"]["repositories"][0]
repository["discover_open_change_requests"] = False
repository["discovery_base_branch"] = None
repository["discovery_limit"] = 0
repository["change_requests"] = ["1"]
output.write_text(json.dumps(config, indent=2, sort_keys=True) + "\n")
PY

"$REMORA_BIN" config lint \
  --kind review-schedule \
  --input "$STATIC_CONFIG" \
  --output "$LINT_REPORT" \
  >/dev/null

"$REMORA_BIN" review-schedule \
  --config "$STATIC_CONFIG" \
  --state-dir "$SCHEDULE_STATE" \
  --dry-run \
  --reasoning-dry-run \
  >/dev/null

python - "$LINT_REPORT" "$SCHEDULE_STATE" <<'PY'
import json
import pathlib
import sys

lint = json.loads(pathlib.Path(sys.argv[1]).read_text())
state = pathlib.Path(sys.argv[2])
report_path = state / "review-schedule-report.json"
item_path = state / "runs" / "0000-brittonr-tile-1" / "review-schedule-item.json"

if lint.get("status") != "ok" or lint.get("diagnostic_count") != 0:
    raise SystemExit(f"static Tile schedule lint did not pass cleanly: {lint!r}")
for path in [report_path, item_path, state / "review-schedule-rollup.json", state / "review-schedule-index.json"]:
    if not path.exists():
        raise SystemExit(f"missing schedule artifact {path}")

report = json.loads(report_path.read_text())
item = json.loads(item_path.read_text())
rollup = json.loads((state / "review-schedule-rollup.json").read_text())
runs = report.get("runs") or []
if report.get("run_count") != 1 or len(runs) != 1:
    raise SystemExit(f"expected exactly one planned run: {report!r}")
expected = {
    "provider": "GitHub",
    "change_request_id": "1",
    "reasoning_cli": "clankers",
    "reasoning_provider": "openai-codex",
    "reasoning_model": "openai-codex/gpt-5.3-codex",
    "reasoning_fallbacks": ["qwen36-local"],
    "status": "planned",
}
for artifact_name, artifact in [("report run", runs[0]), ("schedule item", item)]:
    for key, value in expected.items():
        if artifact.get(key) != value:
            raise SystemExit(f"{artifact_name} {key} mismatch: expected {value!r}, got {artifact.get(key)!r}")
    repo = artifact.get("repository") or {}
    if repo.get("owner") != "brittonr" or repo.get("name") != "tile":
        raise SystemExit(f"{artifact_name} repository mismatch: {repo!r}")
    if artifact.get("reasoning_report_path") is not None:
        raise SystemExit(f"{artifact_name} dry-run should not claim a reasoning report path: {artifact!r}")
    if artifact.get("reasoning_attempts") != [] or artifact.get("reasoning_accepted_attempt_index") is not None:
        raise SystemExit(f"{artifact_name} dry-run should expose empty actual attempt evidence: {artifact!r}")

for key in ["reasoning_attempt_count", "reasoning_fallback_attempt_count", "reasoning_accepted_fallback_count"]:
    if rollup.get(key) != 0:
        raise SystemExit(f"rollup {key} mismatch: expected 0, got {rollup.get(key)!r}")

print(json.dumps({
    "status": "pass",
    "schedule_report": str(report_path),
    "schedule_item": str(item_path),
    "reasoning_cli": item["reasoning_cli"],
    "reasoning_provider": item["reasoning_provider"],
    "reasoning_model": item["reasoning_model"],
    "reasoning_fallbacks": item["reasoning_fallbacks"],
    "reasoning_attempt_count": rollup["reasoning_attempt_count"],
}, sort_keys=True))
PY
