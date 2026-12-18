#!/usr/bin/env bash
set -euo pipefail

ROOT=${ROOT:-$(pwd)}
if [[ -z "${REMORA_BIN:-}" ]]; then
  TARGET_DIR=$(cargo metadata --no-deps --format-version 1 | python -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
  REMORA_BIN="$TARGET_DIR/debug/remora"
fi
OUT_DIR=${OUT_DIR:-"$ROOT/target/disposable-forge-dogfood-lane"}
mkdir -p "$OUT_DIR"

python - <<'PY'
import json, os, pathlib
out = pathlib.Path(os.environ["OUT_DIR"])

bounds = {
    "max_candidates": 128,
    "max_ci_log_context_bytes": 65536,
    "max_generated_diff_bytes": 524288,
    "max_manifests": 64,
    "max_queued_change_requests": 16,
    "max_release_note_context_bytes": 65536,
    "max_repair_attempts": 1,
    "max_repositories": 16,
    "max_retry_attempts": 2,
    "max_review_comments": 32,
    "max_review_files": 64,
    "max_review_hunks": 256,
    "max_review_lines": 4096,
    "max_update_batch_size": 4,
}
forgejo = {
    "api_base_url": "https://forge.example",
    "base_branch": "main",
    "head_branch": "remora/update",
    "max_response_bytes": 16384,
    "owner": "remora-dogfood",
    "repository": "remora-disposable-fixture",
    "token_env": "REMORA_FORGEJO_TOKEN_NOT_SET",
}
operator = {
    "bounds": bounds,
    "contract_authority": {
        "mode": "nickel-only",
        "owner": "nickel",
        "policy": "external operator/dashboard-facing contracts are declared in Nickel; Rust validates runtime receipts without parallel JSON Schema exports",
        "prohibited_parallel_formats": ["json-schema"],
    },
    "forge_capabilities": {
        "auto_merge": False,
        "comments": True,
        "draft_change_requests": True,
        "inline_review_comments": True,
        "labels": True,
        "patch_series": False,
        "review_submission": True,
        "reviewers": True,
        "status_checks": True,
    },
    "grouping": {"max_updates_per_change_request": 4, "separate_security_updates": True},
    "publication": {"enabled": True, "forgejo": forgejo, "github": None, "provider": "Forgejo"},
    "reasoning": {
        "binary": "clankers",
        "cli": "clankers",
        "max_stderr_bytes": None,
        "max_stdout_bytes": None,
        "model": None,
        "provider": None,
        "timeout_secs": None,
        "toolsets": None,
    },
    "review": {"escalate_on_low_confidence": True, "min_confidence_to_comment": 80, "tone": "concise, evidence-backed, forge-neutral"},
    "schedule": {"enabled": False, "max_runs_per_invocation": 1, "repositories": [], "retention_run_count": 2, "summary_fail_on": ["failed"]},
    "update_policy": {
        "isolate_security_updates": True,
        "publication_mode": "DraftChangeRequest",
        "require_hermes_for_major": True,
        "required_checks": [{"command": "cargo check --workspace --all-targets"}],
    },
}
lane = {
    "mode": "DryRun",
    "provider": "Forgejo",
    "api_base_url": forgejo["api_base_url"],
    "owner": forgejo["owner"],
    "repository": forgejo["repository"],
    "base_branch": forgejo["base_branch"],
    "head_branch": forgejo["head_branch"],
    "allowed_api_base_urls": [forgejo["api_base_url"]],
    "disposable_markers": ["disposable", "dogfood"],
}
preflight = {
    "status": "Ready",
    "root": "/tmp/remora-disposable-fixture",
    "command_count": 1,
    "mutating_command_count": 1,
    "checks": [{"name": "git_available", "status": "Pass", "detail": "git found"}],
}
execution_report = {
    "status": "Succeeded",
    "preflight": preflight,
    "results": [{
        "phase": "Effect",
        "effect_index": 1,
        "result": {
            "command": {
                "program": "cargo",
                "args": ["check", "--workspace", "--all-targets"],
                "working_directory": "/tmp/remora-disposable-fixture",
                "description": "run checks on `remora/update`",
                "mutates_workspace": False,
            },
            "status": "Succeeded",
            "exit_code": 0,
            "stdout_bytes": 0,
            "stderr_bytes": 0,
            "stdout": "",
            "stderr": "",
        },
    }],
    "workspace_summary": {
        "root": "/tmp/remora-disposable-fixture",
        "changed_file_count": 1,
        "changed_files": ["Cargo.lock"],
        "diff_stat": "Cargo.lock | 2 +-",
        "diff_stat_bytes": 18,
    },
    "prepared_commit": {
        "branch_name": "remora/update",
        "commit_id": "abc123",
        "subject": "Update serde",
        "committed_file_count": 1,
        "pushed_ref": {
            "remote": "origin",
            "ref_name": "refs/heads/remora/update",
            "commit_id": "abc123",
            "stdout_bytes": 0,
            "stderr_bytes": 0,
        },
    },
    "change_request_drafts": [{
        "effect_index": 2,
        "title": "Update serde",
        "body": "Prepared by guarded execution.",
        "branch_name": "remora/update",
        "mode": "DraftChangeRequest",
        "changed_file_count": 1,
        "changed_files": ["Cargo.lock"],
        "diff_stat": "Cargo.lock | 2 +-",
        "diff_stat_bytes": 18,
        "commit_id": "abc123",
        "prepared_branch_name": "remora/update",
        "pushed_ref": "refs/heads/remora/update",
    }],
}
apply = {
    "command": "apply",
    "mode": "execute",
    "effect_count": 1,
    "effects": [],
    "execution_plan": {
        "preflight": preflight,
        "setup_commands": [],
        "effects": [],
        "cleanup_commands": [],
        "isolation": None,
        "git_push": None,
    },
    "execution_report": execution_report,
}
for name, obj in [("operator.json", operator), ("lane.json", lane), ("apply-report.json", apply)]:
    (out / name).write_text(json.dumps(obj, indent=2, sort_keys=True) + "\n")
PY

python -m json.tool "$OUT_DIR/operator.json" >/dev/null
python -m json.tool "$OUT_DIR/lane.json" >/dev/null
python -m json.tool "$OUT_DIR/apply-report.json" >/dev/null
"$REMORA_BIN" disposable-forge-dogfood \
  --dry-run \
  --lane-config "$OUT_DIR/lane.json" \
  --config "$OUT_DIR/operator.json" \
  --execution-report "$OUT_DIR/apply-report.json" \
  --state-dir "$OUT_DIR/dry-run" > "$OUT_DIR/dry-run-report.json"
"$REMORA_BIN" disposable-forge-dogfood \
  --execute \
  --lane-config "$OUT_DIR/lane.json" \
  --config "$OUT_DIR/operator.json" \
  --execution-report "$OUT_DIR/apply-report.json" \
  --state-dir "$OUT_DIR/execute-blocked" > "$OUT_DIR/execute-blocked-report.json"

python - <<'PY'
import json, os, pathlib
out = pathlib.Path(os.environ["OUT_DIR"])
dry = json.loads((out / "dry-run-report.json").read_text())
blocked = json.loads((out / "execute-blocked-report.json").read_text())
assert dry["status"] == "ready", dry
assert dry["readiness"]["status"] == "Ready", dry
assert (out / "dry-run" / "input-config.json").exists()
assert (out / "dry-run" / "git-preparation.json").exists()
assert (out / "dry-run" / "pushed-ref.json").exists()
assert (out / "dry-run" / "checks.json").exists()
assert (out / "dry-run" / "provider-readiness.json").exists()
assert (out / "dry-run" / "publication-result.json").exists()
assert (out / "dry-run" / "final-status.json").exists()
assert blocked["status"] == "blocked", blocked
assert "provider-mutation-not-explicitly-allowed" in blocked["readiness"]["block_reasons"], blocked
assert (out / "execute-blocked" / "publication-block.json").exists()
print(json.dumps({"status": "ok", "dry_run": dry["status"], "execute_without_mutation_flag": blocked["status"]}, sort_keys=True))
PY
