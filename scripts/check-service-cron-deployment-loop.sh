#!/usr/bin/env bash
set -euo pipefail

ROOT=${ROOT:-$(pwd)}
OUT_DIR=${OUT_DIR:-$PWD/service-cron-deployment-loop}
CHANGEBOT_BIN=${CHANGEBOT_BIN:-changebot}

CRON_DOC="$ROOT/docs/examples/review-schedule-cron.md"
SYSTEMD_DOC="$ROOT/docs/examples/review-schedule-systemd.md"
SAMPLE_CONFIG="$ROOT/docs/examples/review-schedule-dry-run-config.json"
OPERATOR_DOC="$ROOT/docs/operator-policy.md"
README_DOC="$ROOT/README.md"
LINT_REPORT="$OUT_DIR/review-schedule-dry-run-config-lint.json"
SCHEDULE_STATE="$OUT_DIR/schedule-state"

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR" "$SCHEDULE_STATE"

python -m json.tool "$SAMPLE_CONFIG" >/dev/null

"$CHANGEBOT_BIN" config lint \
  --kind review-schedule \
  --input "$SAMPLE_CONFIG" \
  --output "$LINT_REPORT" \
  >/dev/null

"$CHANGEBOT_BIN" review-schedule \
  --config "$SAMPLE_CONFIG" \
  --state-dir "$SCHEDULE_STATE" \
  --dry-run \
  >/dev/null

"$CHANGEBOT_BIN" review-schedule summarize \
  --state-dir "$SCHEDULE_STATE" \
  --format text \
  --config "$SAMPLE_CONFIG" \
  >"$OUT_DIR/review-schedule-summary.txt"

"$CHANGEBOT_BIN" review-schedule status \
  --state-dir "$SCHEDULE_STATE" \
  --format json \
  --config "$SAMPLE_CONFIG" \
  >"$OUT_DIR/review-schedule-status.json"

python - "$CRON_DOC" "$SYSTEMD_DOC" "$SAMPLE_CONFIG" "$OPERATOR_DOC" "$README_DOC" "$LINT_REPORT" "$SCHEDULE_STATE" "$OUT_DIR/review-schedule-status.json" <<'PY'
import json
import pathlib
import sys
cron_doc, systemd_doc, sample_config, operator_doc, readme_doc, lint_report, state_dir, status_json = map(pathlib.Path, sys.argv[1:])
texts = {
    "cron": cron_doc.read_text(),
    "systemd": systemd_doc.read_text(),
    "operator": operator_doc.read_text(),
    "readme": readme_doc.read_text(),
}
required = {
    "cron": [
        "changebot review-schedule \\",
        "changebot review-schedule summarize \\",
        "changebot review-schedule status \\",
        "review-schedule-report.json",
        "review-schedule-rollup.json",
        "review-schedule-index.json",
        "review-schedule-pre-run-failure.json",
        "review-schedule-last-status.json",
        "failure_code_counts",
        "Do not include raw provider payloads",
    ],
    "systemd": [
        "ExecStart=/usr/bin/changebot review-schedule",
        "--dry-run",
        "ExecStartPost=/usr/bin/changebot review-schedule summarize",
        "ExecStartPost=/usr/bin/changebot review-schedule status",
        "review-schedule-last-status.json",
        "review-schedule-pre-run-failure.json",
        "NoNewPrivileges=true",
        "ProtectSystem=strict",
    ],
    "operator": [
        "docs/examples/review-schedule-cron.md",
        "docs/examples/review-schedule-systemd.md",
        "docs/examples/review-schedule-dry-run-config.json",
        "review-schedule status",
        "failure_code_counts",
    ],
    "readme": [
        "docs/examples/review-schedule-cron.md",
        "docs/examples/review-schedule-systemd.md",
        "docs/examples/review-schedule-dry-run-config.json",
    ],
}
missing = []
for name, phrases in required.items():
    missing.extend(f"{name}:{phrase}" for phrase in phrases if phrase not in texts[name])
if missing:
    raise SystemExit(f"service cron docs missing required phrases: {missing}")
config = json.loads(sample_config.read_text())
if config["publication"]["enabled"] or config["publication"]["provider"] is not None:
    raise SystemExit("sample config must keep publication disabled and provider unset")
repo = config["schedule"]["repositories"][0]
if repo["change_requests"] != ["dry-run-example-1"] or repo["discover_open_change_requests"]:
    raise SystemExit("sample config must use explicit dry-run queue without discovery")
if repo["github"]["token_env"] != "CHANGEBOT_DRY_RUN_TOKEN_NOT_SET":
    raise SystemExit("sample config must use a clearly unset token env name")
lint = json.loads(lint_report.read_text())
if lint.get("status") != "ok" or lint.get("kind") != "review-schedule" or lint.get("diagnostic_count") != 0:
    raise SystemExit(f"dry-run sample config lint failed: {lint!r}")
state = state_dir
for artifact in [
    "review-schedule-report.json",
    "review-schedule-rollup.json",
    "review-schedule-index.json",
    "review-schedule-last-status.json",
]:
    if not (state / artifact).exists():
        raise SystemExit(f"missing dry-run state artifact: {artifact}")
report = json.loads((state / "review-schedule-report.json").read_text())
status = json.loads(status_json.read_text())
last_status = json.loads((state / "review-schedule-last-status.json").read_text())
if report.get("mode") != "dry-run":
    raise SystemExit(f"review-schedule sample did not run in dry-run mode: {report!r}")
if status.get("command") != "review-schedule status" or last_status.get("command") != "review-schedule last-status":
    raise SystemExit(f"status artifacts do not expose stable command names: {status!r} {last_status!r}")
print(json.dumps({
    "status": "pass",
    "sample_config": str(sample_config),
    "state_dir": str(state),
    "lint_report": str(lint_report),
    "mode": report.get("mode"),
}, sort_keys=True))
PY
