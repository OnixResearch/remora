#!/usr/bin/env bash
set -euo pipefail
SOURCE_ROOT="${SOURCE_ROOT:-${ROOT:-$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)}}"
OUT_DIR="${OUT_DIR:-${1:-${SOURCE_ROOT}/target/nickel-pipeline-demo}}"
PIPELINE="${SOURCE_ROOT}/config/remora/pipeline-default.ncl"
SCRATCH_ROOT=${TMPDIR:-/tmp}
SCRATCH=$(mktemp -d "${SCRATCH_ROOT%/}/remora-nickel-pipeline.XXXXXX")
cleanup() { rm -rf "$SCRATCH"; }
trap cleanup EXIT
REMORA_BIN="${REMORA_BIN:-${CARGO_TARGET_DIR:-${SOURCE_ROOT}/target}/debug/remora}"

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR/configs"

echo "[nickel] typecheck default pipeline"
nickel typecheck "$PIPELINE"

echo "[fixture] generate live radar demo state"
"$REMORA_BIN" radar-demo --output-dir "$OUT_DIR" >"$SCRATCH/radar-demo.json"

echo "[nickel] export manifest and stage configs"
nickel export "$PIPELINE" --field manifest -o "$OUT_DIR/configs/pipeline-manifest.json"
nickel export "$PIPELINE" --field configs.extraction_radar -o "$OUT_DIR/configs/extraction-radar.json"
nickel export "$PIPELINE" --field configs.tigerstyle_radar -o "$OUT_DIR/configs/tigerstyle-radar.json"
nickel export "$PIPELINE" --field configs.external_analysis -o "$OUT_DIR/configs/external-analysis.json"
nickel export "$PIPELINE" --field configs.radar_correlate -o "$OUT_DIR/configs/radar-correlate.json"

PIPELINE_CONTRACTS="$OUT_DIR/configs/pipeline-contracts.stdout.json"
"$REMORA_BIN" pipeline contracts > "$PIPELINE_CONTRACTS"

echo "[run] execute Nickel-exported manifest with lint-before-stage receipts"
"$REMORA_BIN" pipeline run --manifest "$OUT_DIR/configs/pipeline-manifest.json" --output "$OUT_DIR/configs/pipeline-run-report.json" --junit-output "$OUT_DIR/configs/pipeline-run-report.xml" >/dev/null
python3 - "$OUT_DIR" "$SOURCE_ROOT" "$PIPELINE_CONTRACTS" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
source_root = pathlib.Path(sys.argv[2])
discovery = json.loads(pathlib.Path(sys.argv[3]).read_text())
manifest = json.loads((root / "configs" / "pipeline-manifest.json").read_text())
authority = manifest.get("contract_authority", {})
assert authority.get("owner") == "nickel", authority
assert authority.get("mode") == "nickel-only", authority
assert authority.get("prohibited_parallel_formats") == ["json-schema"], authority
assert discovery["command"] == "pipeline contracts", discovery
assert discovery["status"] == "available", discovery
assert discovery["template_path"] == "config/remora/pipeline-default.ncl", discovery
assert discovery["manifest_field"] == "manifest", discovery
assert discovery["contract_authority"] == authority, discovery
for candidate in source_root.glob("**/*"):
    if not candidate.is_file():
        continue
    rel = candidate.as_posix()
    if "/target/" in rel or rel.startswith("target/") or "/.git/" in rel:
        continue
    name = candidate.name.lower()
    if ("pipeline" in rel or "radar" in rel) and (
        name.endswith(".schema.json") or name.endswith(".jsonschema") or name.endswith(".json-schema.json")
    ):
        raise SystemExit(f"parallel JSON Schema pipeline contract is forbidden by Nickel-only policy: {candidate}")
report = json.loads((root / "configs" / "pipeline-run-report.json").read_text())
assert report["command"] == "pipeline run", report
assert report["status"] == "ok", report
assert report["stage_count"] == 4, report
assert report["diagnostic_count"] == 0, report
assert [stage["kind"] for stage in report["stages"]] == [
    "extraction-radar", "tigerstyle-radar", "external-analysis", "radar-correlate"
], report
for stage in report["stages"]:
    assert stage["status"] == "ok", stage
    assert stage["report_path"], stage
junit = (root / "configs" / "pipeline-run-report.xml").read_text()
assert '<testsuite name="remora.pipeline.run" tests="4" failures="0" skipped="0" errors="0">' in junit, junit
assert '<testcase classname="remora.pipeline" name="extraction-radar"' in junit, junit
PY

"$REMORA_BIN" pipeline summarize --input "$OUT_DIR/configs/pipeline-run-report.json" --output "$OUT_DIR/configs/pipeline-run-summary.txt" >/dev/null
"$REMORA_BIN" pipeline sarif --input "$OUT_DIR/configs/pipeline-run-report.json" --output "$OUT_DIR/configs/pipeline-run-report.sarif" >/dev/null
python3 - "$OUT_DIR" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
summary = (root / "configs" / "pipeline-run-summary.txt").read_text()
assert "pipeline run: status=ok stages=4 skipped=0 failed=0 diagnostics=0" in summary, summary
assert "stage extraction-radar: status=ok" in summary, summary
assert "stage radar-correlate: status=ok" in summary, summary
sarif = json.loads((root / "configs" / "pipeline-run-report.sarif").read_text())
assert sarif["version"] == "2.1.0", sarif
assert sarif["runs"][0]["properties"]["command"] == "pipeline sarif", sarif
assert sarif["runs"][0]["properties"]["diagnosticCount"] == 0, sarif
assert sarif["runs"][0]["results"] == [], sarif
PY

echo "[run] resume skips completed Nickel-exported stages"
"$REMORA_BIN" pipeline run --manifest "$OUT_DIR/configs/pipeline-manifest.json" --resume --output "$OUT_DIR/configs/pipeline-run-resume-report.json" >/dev/null
python3 - "$OUT_DIR" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
report = json.loads((root / "configs" / "pipeline-run-resume-report.json").read_text())
assert report["command"] == "pipeline run", report
assert report["status"] == "ok", report
assert report["stage_count"] == 4, report
assert report["skipped_stage_count"] == 4, report
assert [stage["status"] for stage in report["stages"]] == ["skipped", "skipped", "skipped", "skipped"], report
assert all(stage["report_path"] for stage in report["stages"]), report
PY

echo "[lint] aggregate manifest lint"
"$REMORA_BIN" pipeline lint --manifest "$OUT_DIR/configs/pipeline-manifest.json" --output "$OUT_DIR/configs/pipeline-lint-report.json" >/dev/null
python3 - "$OUT_DIR" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
report = json.loads((root / "configs" / "pipeline-lint-report.json").read_text())
assert report["command"] == "pipeline lint", report
assert report["status"] == "ok", report
assert report["stage_count"] == 4, report
assert report["diagnostic_count"] == 0, report
assert [stage["kind"] for stage in report["stages"]] == [
    "extraction-radar", "tigerstyle-radar", "external-analysis", "radar-correlate"
], report
PY

echo "[negative] contracts reject invalid fixtures"
expect_nickel_failure() {
  local file=$1
  local field=$2
  local log="$OUT_DIR/configs/$(basename "$file" .ncl).err"
  if nickel export "$SOURCE_ROOT/$file" --field "$field" > /dev/null 2> "$log"; then
    echo "expected Nickel export failure for $file --field $field" >&2
    exit 1
  fi
  test -s "$log"
}
expect_nickel_failure config/remora/fixtures/pipeline-invalid-absolute-path.ncl manifest
expect_nickel_failure config/remora/fixtures/pipeline-invalid-empty-id.ncl configs.radar_correlate
expect_nickel_failure config/remora/fixtures/pipeline-invalid-stale-tigerstyle-policy.ncl configs.tigerstyle_radar
expect_nickel_failure config/remora/fixtures/pipeline-invalid-external-source.ncl manifest
expect_nickel_failure config/remora/fixtures/pipeline-invalid-digest.ncl manifest
expect_nickel_failure config/remora/fixtures/pipeline-invalid-bound.ncl configs.external_analysis

echo "[negative] structured Rust lint survives deliberate mismatch"
python3 - "$OUT_DIR" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
radar_path = root / "configs" / "radar-correlate-mismatch.json"
config = json.loads((root / "configs" / "radar-correlate.json").read_text())
config["extraction_candidates_path"] = str(root / "state" / "tigerstyle" / "tigerstyle-findings.json")
radar_path.write_text(json.dumps(config, indent=2) + "\n")
PY
if "$REMORA_BIN" config lint --kind radar-correlate --input "$OUT_DIR/configs/radar-correlate-mismatch.json" --output "$OUT_DIR/configs/radar-correlate-mismatch-lint.json" >/dev/null 2>"$SCRATCH/mismatch.err"; then
  echo "expected radar-correlate mismatch lint failure" >&2
  exit 1
fi
"$REMORA_BIN" pipeline sarif --input "$OUT_DIR/configs/radar-correlate-mismatch-lint.json" --output "$OUT_DIR/configs/radar-correlate-mismatch-lint.sarif" >/dev/null
python3 - "$OUT_DIR" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
report = json.loads((root / "configs" / "radar-correlate-mismatch-lint.json").read_text())
diag = report["diagnostics"][0]
assert report["status"] == "error", report
assert diag["code"] == "artifact_kind_mismatch", diag
assert diag["field"] == "radar_correlation.extraction_candidates_path", diag
assert diag["artifact_role"] == "extraction_candidates", diag
sarif = json.loads((root / "configs" / "radar-correlate-mismatch-lint.sarif").read_text())
assert sarif["runs"][0]["properties"]["diagnosticCount"] == 1, sarif
assert sarif["runs"][0]["results"][0]["ruleId"] == "artifact_kind_mismatch", sarif
assert sarif["runs"][0]["results"][0]["level"] == "error", sarif
PY

echo "nickel pipeline config check passed: $OUT_DIR"
