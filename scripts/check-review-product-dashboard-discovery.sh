#!/usr/bin/env bash
set -euo pipefail

ROOT=${ROOT:-$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)}
OUT_DIR=${OUT_DIR:-${ROOT}/target/review-product-dashboard-discovery}
REMORA_BIN=${REMORA_BIN:-${CARGO_TARGET_DIR:-${ROOT}/target}/debug/remora}
CONFIG=${ROOT}/docs/examples/review-product-dashboard-discovery-config.json
INPUT=${ROOT}/docs/examples/review-product-dashboard-discovery-input.json
FIXTURE=${ROOT}/docs/examples/review-product-dashboard-discovery.json
TEMPLATE=${ROOT}/config/remora/review-product-template.ncl
STATE_DIR=${OUT_DIR}/state

rm -rf "$OUT_DIR"
mkdir -p "$STATE_DIR"

echo "[run] orchestrate saved Remora review fixture"
"$REMORA_BIN" review-orchestrate \
  --config "$CONFIG" \
  --input "$INPUT" \
  --state-dir "$STATE_DIR" \
  >"$OUT_DIR/review-orchestration.stdout.json"

echo "[run] discover review-product template contract"
"$REMORA_BIN" review-product-template >"$OUT_DIR/review-product-template.stdout.json"

echo "[nickel] export review-product template manifest"
nickel export "$TEMPLATE" --field manifest -o "$OUT_DIR/review-product-template-manifest.json"

echo "[run] summarize review-product artifact health"
"$REMORA_BIN" review-product summarize \
  --state-dir "$STATE_DIR" \
  >"$OUT_DIR/review-product-summary.stdout.json"

echo "[check] validate dashboard discovery inputs"
python - "$OUT_DIR" "$FIXTURE" <<'PY'
import json
import pathlib
import sys

out = pathlib.Path(sys.argv[1])
fixture_path = pathlib.Path(sys.argv[2])
fixture = json.loads(fixture_path.read_text())
if fixture.get("schema_version") != "remora.review-product-dashboard-discovery-example.v1":
    raise SystemExit("unexpected dashboard discovery fixture schema_version")
orch = json.loads((out / "state" / "review-orchestration-report.json").read_text())
template = json.loads((out / "review-product-template.stdout.json").read_text())
template_manifest = json.loads((out / "review-product-template-manifest.json").read_text())
contract_authority = template_manifest.get("contract_authority", {})
if contract_authority.get("owner") != "nickel" or contract_authority.get("mode") != "nickel-only":
    raise SystemExit(f"unexpected Nickel contract authority: {contract_authority!r}")
if contract_authority.get("prohibited_parallel_formats") != ["json-schema"]:
    raise SystemExit(f"unexpected prohibited contract formats: {contract_authority!r}")
summary = json.loads((out / "review-product-summary.stdout.json").read_text())
stdout_orch = json.loads((out / "review-orchestration.stdout.json").read_text())
if stdout_orch != orch:
    raise SystemExit("stdout orchestration receipt differs from persisted report")
if fixture.get("contract_authority") != {
    "owner": "nickel",
    "mode": "nickel-only",
    "prohibited_parallel_formats": ["json-schema"],
}:
    raise SystemExit(f"fixture contract authority mismatch: {fixture.get('contract_authority')!r}")
if fixture.get("description") and "JSON Schema" in fixture["description"]:
    raise SystemExit("dashboard fixture must not describe JSON Schema as a contract authority")
for field in fixture.get("required_receipt_fields", []):
    if not orch.get(field):
        raise SystemExit(f"missing orchestration receipt field: {field}")
if orch["review_product_template_path"] != template["template_path"]:
    raise SystemExit("template path mismatch between orchestration receipt and template discovery command")
if template["schema_version"] != template_manifest["schema_version"]:
    raise SystemExit("unexpected template schema_version")
if template.get("template_id") != template_manifest["template_id"]:
    raise SystemExit("template id mismatch between CLI discovery and Nickel manifest")
if template.get("artifact_count") != len(template_manifest["artifacts"]):
    raise SystemExit("artifact count mismatch between CLI discovery and Nickel manifest")
summary_contract = template_manifest["summary_contract"]
if summary.get("schema_version") != summary_contract["schema_version"]:
    raise SystemExit("unexpected review-product summary schema_version")
if summary.get("command") != summary_contract["command"]:
    raise SystemExit("summary command differs from Nickel summary contract")
if summary_contract["run_command"] != "remora review-product summarize --state-dir <state-dir>":
    raise SystemExit("Nickel summary run_command mismatch")
if summary.get("status") not in summary_contract["allowed_statuses"]:
    raise SystemExit("summary status is not allowed by Nickel summary contract")
if summary.get("status") != "pass":
    raise SystemExit(f"review-product summary did not pass: {summary!r}")
missing_summary_fields = [field for field in summary_contract["required_fields"] if field not in summary]
if missing_summary_fields:
    raise SystemExit(f"summary missing Nickel-required fields: {missing_summary_fields}")
if summary.get("state_dir") != orch["state_dir"]:
    raise SystemExit("summary state_dir differs from orchestration receipt")
if summary.get("review_product_report_path") != orch["review_product_report_path"]:
    raise SystemExit("summary report path differs from orchestration receipt")
product_report_path = pathlib.Path(orch["review_product_report_path"])
if not product_report_path.exists():
    raise SystemExit(f"missing review product report: {product_report_path}")
product_report = json.loads(product_report_path.read_text())
if product_report.get("input_source") != "review-state":
    raise SystemExit("review-product report should be derived from review-state")
if summary.get("input_source") != product_report.get("input_source"):
    raise SystemExit("summary input_source differs from product report")
if summary.get("artifact_count") != product_report.get("artifact_count"):
    raise SystemExit("summary artifact_count differs from product report")
if summary.get("surface_count") != product_report.get("surface_count"):
    raise SystemExit("summary surface_count differs from product report")
missing_artifacts = []
declared_artifact_paths = list(product_report.get("paths", {}).values())
for artifact_path_text in declared_artifact_paths:
    artifact_path = pathlib.Path(artifact_path_text)
    if not artifact_path.exists():
        missing_artifacts.append(str(artifact_path))
if missing_artifacts:
    raise SystemExit(f"missing dashboard artifacts: {missing_artifacts}")
if summary.get("declared_artifact_count") != len(declared_artifact_paths):
    raise SystemExit("summary declared artifact count differs from product report")
if summary.get("present_artifact_count") != len(declared_artifact_paths):
    raise SystemExit("summary present artifact count differs from product report")
if summary.get("missing_artifact_count") != 0 or summary.get("missing_artifact_paths"):
    raise SystemExit("summary reported missing artifacts despite fixture artifacts existing")
roles = {entry["role"] for entry in fixture["dashboard_inputs"]}
manifest_dashboard_inputs = {entry["role"]: entry for entry in template_manifest["dashboard_inputs"]}
fixture_dashboard_inputs = {entry["role"]: entry for entry in fixture["dashboard_inputs"]}
if {"review_dashboard", "review_product_report", "review_product_template", "review_product_summary"} - roles:
    raise SystemExit("dashboard fixture omits required input roles")
for role in ("review_product_report", "review_product_template", "review_product_summary"):
    if fixture_dashboard_inputs.get(role) != manifest_dashboard_inputs.get(role):
        raise SystemExit(f"dashboard fixture role {role!r} differs from Nickel manifest")
if summary_contract["dashboard_role"] != "review_product_summary":
    raise SystemExit("Nickel summary contract dashboard_role mismatch")
receipt = {
    "status": "pass",
    "schema_version": fixture["schema_version"],
    "state_dir": orch["state_dir"],
    "review_product_report_path": orch["review_product_report_path"],
    "review_product_template_path": orch["review_product_template_path"],
    "artifact_count": product_report["artifact_count"],
    "summary_schema_version": summary["schema_version"],
    "summary_status": summary["status"],
    "summary_missing_artifact_count": summary["missing_artifact_count"],
    "template_schema_version": template["schema_version"],
    "template_summary_schema_version": summary_contract["schema_version"],
}
(out / "dashboard-discovery-check.json").write_text(json.dumps(receipt, indent=2) + "\n")
print(json.dumps(receipt, sort_keys=True))
PY

echo "review-product dashboard discovery check passed: $OUT_DIR"
