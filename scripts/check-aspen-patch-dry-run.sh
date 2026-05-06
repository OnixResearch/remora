#!/usr/bin/env bash
set -euo pipefail

ROOT=${ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}
OUT_DIR=${OUT_DIR:-$(mktemp -d)}
if [[ -z "${CHANGEBOT_BIN:-}" ]]; then
  TARGET_DIR=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
  CHANGEBOT_BIN="$TARGET_DIR/debug/changebot"
fi

mkdir -p "$OUT_DIR"
report=$OUT_DIR/aspen-patch-dry-run-report.json
"$CHANGEBOT_BIN" aspen-patch-dry-run   --input "$ROOT/docs/examples/aspen-patch-dry-run-input.json"   --output-dir "$OUT_DIR/artifacts" > "$report"

python3 - "$report" "$OUT_DIR/artifacts/aspen-patch-request.json" "$OUT_DIR/artifacts/aspen-patch-result.json" <<'PY'
import json, pathlib, sys
report = json.loads(pathlib.Path(sys.argv[1]).read_text())
request = json.loads(pathlib.Path(sys.argv[2]).read_text())
result = json.loads(pathlib.Path(sys.argv[3]).read_text())
assert report["status"] == "ready", report
assert report["mode"] == "dry-run", report
assert request["repository_id"] == "aspen-repo-1", request
assert request["base_aspen_blake3"].startswith("a"), request
assert request["head_aspen_blake3"].startswith("b"), request
assert result["is_draft"] is True, result
assert result["url"].startswith("aspen://aspen-repo-1/patches/"), result
print(json.dumps({"status":"pass","artifact_dir":str(pathlib.Path(sys.argv[2]).parent)}))
PY
