#!/usr/bin/env bash
set -euo pipefail

ROOT=${ROOT:-$(pwd)}
OUT_DIR=${OUT_DIR:-target/review-product-template-check}
REMORA_BIN=${REMORA_BIN:-${CARGO_TARGET_DIR:-${ROOT}/target}/debug/remora}
TEMPLATE=${ROOT}/config/remora/review-product-template.ncl

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"

echo "[nickel] typecheck review-product template"
nickel typecheck "$TEMPLATE"

echo "[nickel] export review-product template manifest"
nickel export "$TEMPLATE" --field manifest -o "$OUT_DIR/review-product-template.json"

STATE_DIR=$(python - "$OUT_DIR/review-product-template.json" <<'PY'
import json
import sys
print(json.loads(open(sys.argv[1]).read())["state_dir"])
PY
)
rm -rf "$STATE_DIR"

echo "[run] discover review-product template contract"
"$REMORA_BIN" review-product-template >"$OUT_DIR/review-product-template-discovery.stdout.json"

echo "[run] write sample review-product artifacts"
"$REMORA_BIN" review-product-report --state-dir "$STATE_DIR" >"$OUT_DIR/review-product-report.stdout.json"

python - "$OUT_DIR" <<'PY'
import json
import os
import pathlib
import sys

out = pathlib.Path(sys.argv[1])
manifest = json.loads((out / "review-product-template.json").read_text())
if manifest.get("schema_version") != "remora.review-product-template.v1":
    raise SystemExit(f"unexpected template schema: {manifest!r}")
expected = [artifact["path"] for artifact in manifest["artifacts"]]
missing = [path for path in expected if not pathlib.Path(path).exists()]
if missing:
    raise SystemExit(f"missing review-product artifacts from Nickel template: {missing}")
stdout_report = json.loads((out / "review-product-report.stdout.json").read_text())
discovery = json.loads((out / "review-product-template-discovery.stdout.json").read_text())
if discovery.get("schema_version") != manifest["schema_version"]:
    raise SystemExit(f"template discovery schema mismatch: {discovery!r}")
if discovery.get("template_id") != manifest["template_id"]:
    raise SystemExit(f"template discovery id mismatch: {discovery!r}")
if discovery.get("artifact_count") != len(expected):
    raise SystemExit(f"template discovery artifact count mismatch: {discovery!r}")
if discovery.get("template_path") != "config/remora/review-product-template.ncl":
    raise SystemExit(f"template discovery path mismatch: {discovery!r}")
summary_contract = manifest.get("summary_contract", {})
contract_authority = manifest.get("contract_authority", {})
if contract_authority.get("owner") != "nickel" or contract_authority.get("mode") != "nickel-only":
    raise SystemExit(f"unexpected contract authority: {contract_authority!r}")
if contract_authority.get("prohibited_parallel_formats") != ["json-schema"]:
    raise SystemExit(f"unexpected prohibited parallel formats: {contract_authority!r}")
root = pathlib.Path(os.environ.get("ROOT", "."))
for candidate in root.glob("**/*"):
    if not candidate.is_file():
        continue
    rel = candidate.as_posix()
    if "/target/" in rel or rel.startswith("target/") or "/.git/" in rel:
        continue
    name = candidate.name.lower()
    if ("review-product" in rel or "review_product" in rel) and (
        name.endswith(".schema.json") or name.endswith(".jsonschema") or name.endswith(".json-schema.json")
    ):
        raise SystemExit(f"parallel JSON Schema review-product contract is forbidden by Nickel-only policy: {candidate}")
if summary_contract.get("schema_version") != "remora.review-product-summary.v1":
    raise SystemExit(f"unexpected summary contract schema: {summary_contract!r}")
if summary_contract.get("command") != "review-product summarize":
    raise SystemExit(f"unexpected summary receipt command: {summary_contract!r}")
if summary_contract.get("run_command") != "remora review-product summarize --state-dir <state-dir>":
    raise SystemExit(f"unexpected summary run command: {summary_contract!r}")
if summary_contract.get("allowed_statuses") != ["pass", "missing-artifacts"]:
    raise SystemExit(f"unexpected summary allowed statuses: {summary_contract!r}")
dashboard_inputs = {entry["role"]: entry for entry in manifest.get("dashboard_inputs", [])}
if dashboard_inputs.get("review_product_summary", {}).get("schema") != summary_contract["schema_version"]:
    raise SystemExit(f"dashboard summary input does not reference summary contract: {dashboard_inputs!r}")
if stdout_report.get("input_source") != "sample":
    raise SystemExit(f"expected sample fallback report, got {stdout_report!r}")
print(json.dumps({
    "status": "pass",
    "schema_version": manifest["schema_version"],
    "artifact_count": len(expected),
    "summary_schema_version": summary_contract["schema_version"],
}, sort_keys=True))
PY

echo "review-product template check passed: $OUT_DIR"
