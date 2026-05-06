#!/usr/bin/env bash
set -euo pipefail

ROOT=${1:-target/nickel-pipeline-demo}
PIPELINE=config/changebot/pipeline-default.ncl
CHANGE=${CHANGE:-add-nickel-pipeline-config-generation}
SCRATCH_ROOT=${TMPDIR:-/tmp}
SCRATCH=$(mktemp -d "${SCRATCH_ROOT%/}/changebot-nickel-pipeline.XXXXXX")
cleanup() {
  rm -rf "$SCRATCH"
}
trap cleanup EXIT

echo "[nickel] typecheck default pipeline"
nickel typecheck "$PIPELINE"

rm -rf "$ROOT"
mkdir -p "$ROOT/configs"

echo "[fixture] generate live radar demo state"
cargo run -p changebot --quiet -- radar-demo --output-dir "$ROOT" >"$SCRATCH/radar-demo.json"

echo "[nickel] export manifest and stage configs"
nickel export "$PIPELINE" --field manifest -o "$ROOT/configs/pipeline-manifest.json"
nickel export "$PIPELINE" --field configs.extraction_radar -o "$ROOT/configs/extraction-radar.json"
nickel export "$PIPELINE" --field configs.tigerstyle_radar -o "$ROOT/configs/tigerstyle-radar.json"
nickel export "$PIPELINE" --field configs.external_analysis -o "$ROOT/configs/external-analysis.json"
nickel export "$PIPELINE" --field configs.radar_correlate -o "$ROOT/configs/radar-correlate.json"

echo "[run] execute Nickel-exported manifest with lint-before-stage receipts"
cargo run -p changebot --quiet -- pipeline run --manifest "$ROOT/configs/pipeline-manifest.json" --output "$ROOT/configs/pipeline-run-report.json" --junit-output "$ROOT/configs/pipeline-run-report.xml" >/dev/null
python - "$ROOT" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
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
assert '<testsuite name="changebot.pipeline.run" tests="4" failures="0" skipped="0" errors="0">' in junit, junit
assert '<testcase classname="changebot.pipeline" name="extraction-radar"' in junit, junit
PY

cargo run -p changebot --quiet -- pipeline summarize --input "$ROOT/configs/pipeline-run-report.json" --output "$ROOT/configs/pipeline-run-summary.txt" >/dev/null
cargo run -p changebot --quiet -- pipeline sarif --input "$ROOT/configs/pipeline-run-report.json" --output "$ROOT/configs/pipeline-run-report.sarif" >/dev/null
python - "$ROOT" <<'PY'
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
cargo run -p changebot --quiet -- pipeline run --manifest "$ROOT/configs/pipeline-manifest.json" --resume --output "$ROOT/configs/pipeline-run-resume-report.json" >/dev/null
python - "$ROOT" <<'PY'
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
cargo run -p changebot --quiet -- pipeline lint --manifest "$ROOT/configs/pipeline-manifest.json" --output "$ROOT/configs/pipeline-lint-report.json" >/dev/null
python - "$ROOT" <<'PY'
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
  local log="$ROOT/configs/$(basename "$file" .ncl).err"
  if nickel export "$file" --field "$field" > /dev/null 2> "$log"; then
    echo "expected Nickel export failure for $file --field $field" >&2
    exit 1
  fi
  test -s "$log"
}
expect_nickel_failure config/changebot/fixtures/pipeline-invalid-absolute-path.ncl manifest
expect_nickel_failure config/changebot/fixtures/pipeline-invalid-empty-id.ncl configs.radar_correlate
expect_nickel_failure config/changebot/fixtures/pipeline-invalid-stale-tigerstyle-policy.ncl configs.tigerstyle_radar
expect_nickel_failure config/changebot/fixtures/pipeline-invalid-external-source.ncl manifest
expect_nickel_failure config/changebot/fixtures/pipeline-invalid-digest.ncl manifest
expect_nickel_failure config/changebot/fixtures/pipeline-invalid-bound.ncl configs.external_analysis

echo "[negative] structured Rust lint survives deliberate mismatch"
python - "$ROOT" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
radar_path = root / "configs" / "radar-correlate-mismatch.json"
config = json.loads((root / "configs" / "radar-correlate.json").read_text())
config["extraction_candidates_path"] = str(root / "state" / "tigerstyle" / "tigerstyle-findings.json")
radar_path.write_text(json.dumps(config, indent=2) + "\n")
PY
if cargo run -p changebot --quiet -- config lint --kind radar-correlate --input "$ROOT/configs/radar-correlate-mismatch.json" --output "$ROOT/configs/radar-correlate-mismatch-lint.json" >/dev/null 2>"$SCRATCH/mismatch.err"; then
  echo "expected radar-correlate mismatch lint failure" >&2
  exit 1
fi
cargo run -p changebot --quiet -- pipeline sarif --input "$ROOT/configs/radar-correlate-mismatch-lint.json" --output "$ROOT/configs/radar-correlate-mismatch-lint.sarif" >/dev/null
python - "$ROOT" <<'PY'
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

echo "nickel pipeline config check passed: $ROOT"
