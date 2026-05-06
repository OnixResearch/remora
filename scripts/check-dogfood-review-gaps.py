#!/usr/bin/env python3
"""Deterministic Changebot dogfood review gap checker.

This is intentionally narrow: it catches known high-signal audit classes and
compares them to a tracked known-debt baseline. The gate fails when new debt is
introduced, and remediation should lower the relevant baseline counts.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable


@dataclass(frozen=True)
class Finding:
    rule: str
    severity: str
    path: str
    line: int
    message: str
    snippet: str

    def to_json(self) -> dict:
        return {
            "rule": self.rule,
            "severity": self.severity,
            "path": self.path,
            "line": self.line,
            "message": self.message,
            "snippet": self.snippet,
        }


def read_lines(path: Path) -> list[str]:
    return path.read_text(encoding="utf-8").splitlines()


def add_regex(findings: list[Finding], root: Path, rel: str, rule: str, severity: str, pattern: str, message: str, *, production_only: bool = False) -> None:
    path = root / rel
    if not path.exists():
        return
    regex = re.compile(pattern)
    for idx, line in enumerate(read_lines(path), start=1):
        if production_only and "#[cfg(test)]" in line:
            break
        if regex.search(line):
            findings.append(Finding(rule, severity, rel, idx, message, line.strip()))


def count_lines(path: Path) -> int:
    if not path.exists():
        return 0
    return len(read_lines(path))


def cli_source_paths(root: Path) -> list[Path]:
    paths: list[Path] = []
    wrapper = root / "src/cli.rs"
    if wrapper.exists():
        paths.append(wrapper)
    cli_dir = root / "src/cli"
    if cli_dir.exists():
        paths.extend(sorted(cli_dir.glob("*.rs")))
    return paths


def cli_source_text(root: Path) -> str:
    return "\n".join(path.read_text(encoding="utf-8") for path in cli_source_paths(root))


def run_cmd(argv: list[str], root: Path) -> tuple[int, str, str]:
    try:
        proc = subprocess.run(argv, cwd=root, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=30, check=False)
    except FileNotFoundError as error:
        return 127, "", str(error)
    except subprocess.TimeoutExpired as error:
        return 124, error.stdout or "", error.stderr or "timed out"
    return proc.returncode, proc.stdout, proc.stderr


def binary_path(root: Path) -> str | None:
    env_path = os.environ.get("CHANGEBOT_BIN")
    if env_path:
        return env_path
    candidate = root / "target" / "debug" / "changebot"
    if candidate.exists():
        return str(candidate)
    return None


def collect_cli_ux(root: Path, findings: list[Finding]) -> None:
    binary = binary_path(root)
    if binary is None:
        findings.append(Finding("cli-process-ux-gap", "medium", "src/main.rs", 1, "dogfood review could not find a built changebot binary for process-level CLI UX checks", "missing CHANGEBOT_BIN or target/debug/changebot"))
        return
    checks = [
        ([binary, "--version"], "top-level --version should exit 0"),
        ([binary, "pipeline", "--help"], "nested pipeline --help should exit 0"),
        ([binary, "config", "--help"], "nested config --help should exit 0"),
    ]
    for argv, message in checks:
        code, stdout, stderr = run_cmd(argv, root)
        if code != 0:
            findings.append(Finding("cli-process-ux-gap", "medium", "src/cli.rs", 1230, message, (stderr or stdout).strip().splitlines()[0] if (stderr or stdout).strip() else f"exit={code}"))


def collect_findings(root: Path, include_cli_ux: bool) -> list[Finding]:
    findings: list[Finding] = []
    add_regex(findings, root, "crates/changebot-std/src/reasoning.rs", "reasoning-prompt-in-argv", "high", r"args\.push\(prompt\.to_owned\(\)\)", "reasoning prompt/context is passed through argv")
    add_regex(findings, root, "crates/changebot-std/src/reasoning.rs", "reasoning-predictable-temp-output", "high", r"std::env::temp_dir\(\)", "reasoning output capture uses predictable temp directory paths")
    add_regex(findings, root, "crates/changebot-std/src/commands.rs", "command-wait-with-output", "high", r"\.wait_with_output\(\)", "command output is captured before enforcing configured output caps")
    add_regex(findings, root, "crates/changebot-std/src/commands.rs", "run-checks-shell-c", "high", r"args:\s*vec!\[\"-c\"\.to_owned\(\),\s*command\.to_owned\(\)\]", "RunChecks converts check strings into sh -c execution", production_only=True)
    for path in cli_source_paths(root):
        rel = path.relative_to(root).as_posix()
        add_regex(findings, root, rel, "credentialed-http-allowed", "medium", r"api_base_url\.starts_with\(\"http://\"\)|http:// or https://", "credentialed provider API base URL accepts plaintext HTTP")
    add_regex(findings, root, "crates/changebot-std/src/forgejo.rs", "credentialed-http-allowed", "medium", r"starts_with\(\"http://\"\)|http:// or https://", "credentialed Forgejo API base URL accepts plaintext HTTP")
    add_regex(findings, root, "crates/changebot-std/src/github.rs", "credentialed-http-allowed", "medium", r"starts_with\(\"http://\"\)|http:// or https://", "credentialed GitHub API base URL accepts plaintext HTTP")

    cli_line_counts = [(path.relative_to(root).as_posix(), count_lines(path)) for path in cli_source_paths(root)]
    oversized_cli_modules = [(rel, lines) for rel, lines in cli_line_counts if lines > 5000]
    for rel, lines in oversized_cli_modules:
        findings.append(Finding("cli-god-module-budget", "medium", rel, 1, f"{rel} has {lines} lines; per-module budget is 5000", f"lines={lines}"))

    # One aggregate finding is enough to keep current fixed-tempdir debt visible without making the baseline line-fragile.
    cli_text = cli_source_text(root)
    fixed_temp_matches = re.findall(r"std::env::temp_dir\(\)\.join\(\"changebot-[^\"]+\"\)", cli_text)
    if fixed_temp_matches:
        findings.append(Finding("fixed-tempdir-tests", "low", "src/cli.rs", 8695, f"tests use {len(fixed_temp_matches)} fixed std::env::temp_dir paths", fixed_temp_matches[0]))
    nickel_script = root / "scripts/check-nickel-pipeline-configs.sh"
    if nickel_script.exists():
        for idx, line in enumerate(read_lines(nickel_script), start=1):
            if re.search(r"/tmp/changebot-[A-Za-z0-9_.-]+", line):
                findings.append(Finding("fixed-tempdir-tests", "low", "scripts/check-nickel-pipeline-configs.sh", idx, "Nickel pipeline check uses fixed /tmp changebot paths", line.strip()))
                break

    cli_text = cli_source_text(root)
    if "newest_resume_dependency_timestamp" not in cli_text or "resume_stage_dependency_paths" not in cli_text:
        findings.append(Finding("pipeline-resume-config-only-freshness", "high", "src/cli/pipeline.rs", 159, "pipeline resume freshness must include stage input artifact/dependency freshness checks", "missing resume dependency freshness check"))

    if include_cli_ux:
        collect_cli_ux(root, findings)
    return sorted(findings, key=lambda item: (item.rule, item.path, item.line, item.snippet))


def load_baseline(path: Path) -> dict:
    data = json.loads(path.read_text(encoding="utf-8"))
    if data.get("schema_version") != "changebot.dogfood-review-baseline.v1":
        raise SystemExit(f"unsupported baseline schema_version in {path}")
    return data


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=".")
    parser.add_argument("--baseline", default="config/changebot/dogfood-review-baseline.json")
    parser.add_argument("--output")
    parser.add_argument("--no-cli-ux", action="store_true", help="skip process-level CLI checks")
    args = parser.parse_args()

    root = Path(args.root).resolve()
    baseline_path = root / args.baseline
    baseline = load_baseline(baseline_path)
    findings = collect_findings(root, include_cli_ux=not args.no_cli_ux)
    counts: dict[str, int] = {}
    for finding in findings:
        counts[finding.rule] = counts.get(finding.rule, 0) + 1

    failures: list[str] = []
    rules = dict(baseline.get("rules", {}))
    if args.no_cli_ux:
        rules.pop("cli-process-ux-gap", None)
    for rule, count in sorted(counts.items()):
        max_count = int(rules.get(rule, {}).get("max_count", 0))
        if count > max_count:
            failures.append(f"{rule}: count {count} exceeds baseline max {max_count}")
    for rule, rule_data in sorted(rules.items()):
        max_count = int(rule_data.get("max_count", 0))
        if max_count > 0 and counts.get(rule, 0) == 0:
            failures.append(f"{rule}: baseline expects known debt max {max_count}, but no findings were detected; lower the baseline in the same remediation commit")

    report = {
        "schema_version": "changebot.dogfood-review-report.v1",
        "status": "pass" if not failures else "fail",
        "summary": {
            "finding_count": len(findings),
            "rule_counts": counts,
            "baseline_rules": {rule: data.get("max_count", 0) for rule, data in rules.items()},
        },
        "failures": failures,
        "findings": [finding.to_json() for finding in findings],
    }
    rendered = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output:
        Path(args.output).write_text(rendered, encoding="utf-8")
    else:
        print(rendered, end="")
    return 0 if not failures else 1


if __name__ == "__main__":
    raise SystemExit(main())
