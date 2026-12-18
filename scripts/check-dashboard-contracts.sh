#!/usr/bin/env bash
set -euo pipefail

ROOT="${ROOT:-$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)}"
OUT_DIR="${OUT_DIR:-${ROOT}/target/dashboard-contracts}"
REMORA_BIN="${REMORA_BIN:-${CARGO_TARGET_DIR:-${ROOT}/target}/debug/remora}"
MANIFEST_NCL="${ROOT}/config/remora/dashboard-contracts.ncl"
mkdir -p "${OUT_DIR}"

nix_msg() { printf '[check-dashboard-contracts] %s\n' "$*" >&2; }

nix_msg "typecheck Nickel dashboard contract manifest"
nickel typecheck "${MANIFEST_NCL}"

nix_msg "export Nickel dashboard contract manifest"
nickel export "${MANIFEST_NCL}" --field manifest > "${OUT_DIR}/dashboard-contracts-manifest.json"

nix_msg "run dashboard contract discovery command"
"${REMORA_BIN}" dashboard contracts > "${OUT_DIR}/dashboard-contracts-discovery.json"

export ROOT OUT_DIR
python - <<'PY'
import json
import os
import pathlib

root = pathlib.Path(os.environ["ROOT"])
out = pathlib.Path(os.environ["OUT_DIR"])
manifest = json.loads((out / "dashboard-contracts-manifest.json").read_text())
discovery = json.loads((out / "dashboard-contracts-discovery.json").read_text())

authority = manifest.get("contract_authority", {})
if authority.get("owner") != "nickel" or authority.get("mode") != "nickel-only":
    raise SystemExit(f"unexpected dashboard contract authority: {authority!r}")
if authority.get("prohibited_parallel_formats") != ["json-schema"]:
    raise SystemExit(f"dashboard contracts must prohibit JSON Schema: {authority!r}")
if discovery.get("command") != "dashboard contracts":
    raise SystemExit(f"unexpected discovery command: {discovery!r}")
for field in ["schema_version", "contract_set_id", "manifest_field", "dashboard_contract_count", "contract_authority", "dashboard_contracts"]:
    if discovery.get(field) != manifest.get(field):
        raise SystemExit(f"discovery field {field} does not match Nickel manifest: {discovery.get(field)!r} != {manifest.get(field)!r}")
if discovery.get("manifest_path") != "config/remora/dashboard-contracts.ncl":
    raise SystemExit(f"unexpected manifest_path: {discovery!r}")
if "json-schema" in discovery.get("nickel_export_command", ""):
    raise SystemExit("discovery command referenced JSON Schema")
roles = [entry.get("role") for entry in manifest.get("dashboard_contracts", [])]
if len(roles) != len(set(roles)):
    raise SystemExit(f"duplicate dashboard contract roles: {roles!r}")
required = {"extraction_radar_dashboard", "tigerstyle_radar_dashboard", "radar_correlation_dashboard", "review_dashboard", "review_schedule_rollup", "review_schedule_index", "review_schedule_summary", "review_schedule_status", "review_schedule_last_status"}
missing = sorted(required - set(roles))
if missing:
    raise SystemExit(f"missing dashboard contract roles: {missing}")
for candidate in root.glob("**/*"):
    if not candidate.is_file():
        continue
    rel = candidate.relative_to(root).as_posix()
    if rel.startswith(("target/", ".git/", "result", "remora-self-github-schedule/", "dogfood-fixture-contracts/")):
        continue
    name = candidate.name.lower()
    if "dashboard" in rel.lower() and (
        name.endswith(".schema.json") or name.endswith(".jsonschema") or name.endswith(".json-schema.json")
    ):
        raise SystemExit(f"parallel JSON Schema dashboard contract is forbidden by Nickel-only policy: {candidate}")
print(json.dumps({
    "status": "pass",
    "schema_version": manifest["schema_version"],
    "dashboard_contract_count": manifest["dashboard_contract_count"],
    "manifest_path": discovery["manifest_path"],
}, sort_keys=True))
PY

nix_msg "audit repo source literals against Nickel dashboard contract coverage"
python "${ROOT}/scripts/check-dashboard-contract-coverage.py" > "${OUT_DIR}/dashboard-contract-coverage.json"

nix_msg "dashboard contract check passed: ${OUT_DIR}"
