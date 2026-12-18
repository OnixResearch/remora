#!/usr/bin/env python3
"""Check that dashboard-facing artifact/schema literals are covered by Nickel.

This is intentionally a source-level grep guard: runtime Rust remains the DTO
writer/validator, while Nickel owns external dashboard-facing discovery.
"""
from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST_PATH = ROOT / "config/remora/dashboard-contracts.ncl"

# Dashboard-facing surfaces that are intentionally cataloged in
# config/remora/dashboard-contracts.ncl. Review-product and pipeline manifests
# have their own Nickel authority checks; full internal reports are excluded here.
EXPECTED_ARTIFACTS = {
    "extraction-dashboard.json",
    "tigerstyle-dashboard.json",
    "radar-correlation-dashboard.json",
    "review-dashboard.json",
    "review-schedule-rollup.json",
    "review-schedule-index.json",
    "review-schedule summarize",
    "review-schedule status",
    "review-schedule-last-status.json",
}

EXPECTED_SCHEMAS = {
    "remora.extraction-dashboard.v1",
    "remora.tigerstyle-dashboard.v1",
    "remora.radar-correlation-dashboard.v1",
    "remora.review-dashboard.v1",
    "remora.review-schedule-rollup.v1",
    "remora.review-schedule-index.v1",
    "remora.review-schedule-summary.v1",
    "remora.review-schedule-status.v1",
    "remora.review-schedule-last-status.v1",
}

# Source literals that look dashboard-facing and must either be in the expected
# catalog or consciously excluded because another Nickel manifest owns them.
ALLOWED_NON_DASHBOARD_LITERALS = {
    "remora.dashboard-contracts.v1",
    "remora.review-product-summary.v1",
    "review-product-report.json",
    "review-schedule-report.json",
    "review-schedule-pre-run-failure.json",
    "review-report.json",
    "review-hermes-report.json",
    "review-publish-report.json",
    "review-orchestration-report.json",
    "extraction-report.json",
    "extraction-reasoning-report.json",
    "tigerstyle-report.json",
    "tigerstyle-reasoning-report.json",
    "radar-correlation-report.json",
    "radar-correlation-reasoning-report.json",
    "external-analysis-report.json",
    "vericoder-wrap-report.json",
    "pipeline-run-report.json",
    "report.json",
    "report.xml",
    "report.sarif",
    "artifact-or-report.json",
    "scan-report.json",
    "hermes-report.json",
    "apply-report.json",
    "publish-report.json",
    "orchestration-report.json",
    "final-status.json",
    # Test/temp fixture names and derived text files are not external dashboard contracts.
    "remora-cli-operator-status-input.json",
    "remora-cli-review-schedule-invalid-summary-fail-on-config.json",
    "remora-cli-review-schedule-operator-status-config.json",
    "remora-cli-review-schedule-repo-summary-fail-on-config.json",
    "remora-cli-review-schedule-summary-fail-on-config.json",
    "pipeline-run-lint-failure-summary.txt",
    "previous-rollup-a.json",
    "previous-rollup-b.json",
}

SOURCE_DIRS = [ROOT / "src", ROOT / "crates"]
LITERAL_RE = re.compile(
    r"remora\.[A-Za-z0-9_.-]+\.v1|[A-Za-z0-9_-]+(?:\s+[A-Za-z0-9_-]+)?\.(?:json|txt|sarif|xml)|review-schedule (?:summarize|status)"
)
DASHBOARD_HINT_RE = re.compile(r"dashboard|rollup|index|summary|status", re.IGNORECASE)


def load_manifest() -> dict:
    output = subprocess.check_output(
        ["nickel", "export", str(MANIFEST_PATH.relative_to(ROOT)), "--field", "manifest"],
        cwd=ROOT,
        text=True,
    )
    return json.loads(output)


def source_literals() -> set[str]:
    values: set[str] = set()
    for directory in SOURCE_DIRS:
        for path in directory.rglob("*.rs"):
            text = path.read_text()
            for match in LITERAL_RE.finditer(text):
                value = match.group(0)
                if DASHBOARD_HINT_RE.search(value):
                    values.add(value)
    return values


def main() -> int:
    manifest = load_manifest()
    contracts = manifest.get("dashboard_contracts", [])
    artifact_paths = {entry.get("artifact_path") for entry in contracts}
    schema_versions = {entry.get("schema_version") for entry in contracts}

    missing_artifacts = sorted(EXPECTED_ARTIFACTS - artifact_paths)
    extra_artifacts = sorted(artifact_paths - EXPECTED_ARTIFACTS)
    missing_schemas = sorted(EXPECTED_SCHEMAS - schema_versions)
    extra_schemas = sorted(schema_versions - EXPECTED_SCHEMAS)

    literals = source_literals()
    covered_literals = artifact_paths | schema_versions | ALLOWED_NON_DASHBOARD_LITERALS
    uncovered_literals = sorted(literals - covered_literals)

    if (
        missing_artifacts
        or extra_artifacts
        or missing_schemas
        or extra_schemas
        or uncovered_literals
    ):
        print(
            json.dumps(
                {
                    "status": "fail",
                    "missing_artifacts": missing_artifacts,
                    "extra_artifacts": extra_artifacts,
                    "missing_schemas": missing_schemas,
                    "extra_schemas": extra_schemas,
                    "uncovered_source_literals": uncovered_literals,
                },
                sort_keys=True,
            ),
            file=sys.stderr,
        )
        return 1

    print(
        json.dumps(
            {
                "status": "pass",
                "manifest_path": str(MANIFEST_PATH.relative_to(ROOT)),
                "dashboard_contract_count": len(contracts),
                "covered_artifact_count": len(artifact_paths),
                "covered_schema_count": len(schema_versions),
                "source_literal_count": len(literals),
            },
            sort_keys=True,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
