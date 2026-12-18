#!/usr/bin/env bash
set -euo pipefail
ROOT="${ROOT:-$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)}"
OUT_DIR="${OUT_DIR:-${ROOT}/target/dashboard-contract-chain}"
REMORA_BIN="${REMORA_BIN:-${CARGO_TARGET_DIR:-${ROOT}/target}/debug/remora}"
mkdir -p "${OUT_DIR}"
PIPELINE_CONTRACTS="${OUT_DIR}/pipeline-contracts.stdout.json"
REVIEW_TEMPLATE="${OUT_DIR}/review-product-template.stdout.json"
PIPELINE_MANIFEST="${OUT_DIR}/pipeline-manifest.json"
REVIEW_MANIFEST="${OUT_DIR}/review-product-manifest.json"
DASHBOARD_CHAIN="${OUT_DIR}/dashboard-contract-chain.json"
"${REMORA_BIN}" pipeline contracts > "${PIPELINE_CONTRACTS}"
"${REMORA_BIN}" review-product-template > "${REVIEW_TEMPLATE}"
nickel export "${ROOT}/config/remora/pipeline-default.ncl" --field manifest > "${PIPELINE_MANIFEST}"
nickel export "${ROOT}/config/remora/review-product-template.ncl" --field manifest > "${REVIEW_MANIFEST}"
PIPELINE_CONTRACTS="${PIPELINE_CONTRACTS}" REVIEW_TEMPLATE="${REVIEW_TEMPLATE}" PIPELINE_MANIFEST="${PIPELINE_MANIFEST}" REVIEW_MANIFEST="${REVIEW_MANIFEST}" DASHBOARD_CHAIN="${DASHBOARD_CHAIN}" python3 - <<'PY'
import json, os
from pathlib import Path

def load(name):
    with open(os.environ[name], encoding="utf-8") as handle:
        return json.load(handle)
pipeline_contracts = load("PIPELINE_CONTRACTS")
review_template = load("REVIEW_TEMPLATE")
pipeline_manifest = load("PIPELINE_MANIFEST")
review_manifest = load("REVIEW_MANIFEST")
expected = {"owner":"nickel","mode":"nickel-only","prohibited_parallel_formats":["json-schema"]}
for label, artifact in [("pipeline_contracts", pipeline_contracts), ("pipeline_manifest", pipeline_manifest), ("review_manifest", review_manifest)]:
    authority = artifact.get("contract_authority")
    if authority is None:
        raise SystemExit(f"{label} missing contract_authority")
    if authority.get("owner") != expected["owner"] or authority.get("mode") != expected["mode"]:
        raise SystemExit(f"{label} is not nickel-only")
    prohibited = authority.get("prohibited_parallel_formats") or authority.get("forbidden_parallel_exports") or []
    if "json-schema" not in prohibited:
        raise SystemExit(f"{label} does not prohibit JSON Schema")
receipt = {
    "schema_version": "remora.dashboard-contract-chain.v1",
    "status": "pass",
    "contract_authority": expected,
    "dashboard_inputs": [
        {"role": "pipeline_contracts", "path": os.environ["PIPELINE_CONTRACTS"], "command": pipeline_contracts.get("command")},
        {"role": "review_product_template", "path": os.environ["REVIEW_TEMPLATE"], "command": review_template.get("command")},
        {"role": "pipeline_manifest", "path": os.environ["PIPELINE_MANIFEST"], "schema_version": pipeline_manifest.get("schema_version")},
        {"role": "review_product_manifest", "path": os.environ["REVIEW_MANIFEST"], "schema_version": review_manifest.get("schema_version")},
    ],
}
Path(os.environ["DASHBOARD_CHAIN"]).write_text(json.dumps(receipt, indent=2, sort_keys=True) + "\n", encoding="utf-8")
PY
