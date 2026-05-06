#!/usr/bin/env python3
"""Changebot Aspen Patch publisher wrapper for Aspen's native CLI.

Protocol:
- stdin:  Changebot AspenPatchCreateRequest JSON
- stdout: Changebot AspenPatchCreateResponse JSON

The wrapper delegates to `aspen-cli patch create --json` and intentionally does
not accept credentials as command-line arguments. Configure Aspen auth through
Aspen's normal environment/config (for example ASPEN_TICKET / ASPEN_TOKEN) and
point ASPEN_CLI at a pinned aspen-cli binary when needed.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
from typing import Any

MAX_STDIN_BYTES = 1_048_576
DEFAULT_TIMEOUT_SECS = 30
DEFAULT_MAX_OUTPUT_BYTES = 4096
SECRET_MARKERS = (
    "token",
    "secret",
    "password",
    "credential",
    "authorization",
    "bearer",
    "ASPEN_TOKEN",
    "ASPEN_TICKET",
)


class PublisherError(Exception):
    pass


def fail(message: str, exit_code: int = 1) -> None:
    print(redact(truncate(message, DEFAULT_MAX_OUTPUT_BYTES)), file=sys.stderr)
    raise SystemExit(exit_code)


def truncate(value: str, limit: int) -> str:
    if limit <= 0:
        return ""
    encoded = value.encode("utf-8", errors="replace")
    if len(encoded) <= limit:
        return value
    return encoded[:limit].decode("utf-8", errors="replace") + "…[truncated]"


def redact(value: str) -> str:
    text = value
    for marker in SECRET_MARKERS:
        text = text.replace(marker, "[REDACTED]")
        text = text.replace(marker.lower(), "[REDACTED]")
        text = text.replace(marker.upper(), "[REDACTED]")
    return text


def env_int(name: str, default: int) -> int:
    raw = os.environ.get(name)
    if raw is None or raw == "":
        return default
    try:
        value = int(raw)
    except ValueError as error:
        raise PublisherError(f"{name} must be an integer") from error
    if value <= 0:
        raise PublisherError(f"{name} must be positive")
    return value


def read_request() -> dict[str, Any]:
    data = sys.stdin.buffer.read(MAX_STDIN_BYTES + 1)
    if len(data) > MAX_STDIN_BYTES:
        raise PublisherError("stdin request exceeded 1048576 bytes")
    try:
        request = json.loads(data.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise PublisherError(f"stdin was not valid request JSON: {error}") from error
    if not isinstance(request, dict):
        raise PublisherError("stdin request JSON must be an object")
    return request


def required_string(request: dict[str, Any], field: str) -> str:
    value = request.get(field)
    if not isinstance(value, str) or value == "":
        raise PublisherError(f"request.{field} must be a non-empty string")
    return value


def run_aspen_cli(request: dict[str, Any]) -> dict[str, Any]:
    aspen_cli = os.environ.get("ASPEN_CLI", "aspen-cli")
    timeout_secs = env_int("ASPEN_CLI_TIMEOUT_SECS", DEFAULT_TIMEOUT_SECS)
    max_output_bytes = env_int("ASPEN_CLI_MAX_OUTPUT_BYTES", DEFAULT_MAX_OUTPUT_BYTES)

    repository_id = required_string(request, "repository_id")
    title = required_string(request, "title")
    body = required_string(request, "body")
    base = required_string(request, "base_aspen_blake3")
    head = required_string(request, "head_aspen_blake3")

    command = [
        aspen_cli,
        "--json",
        "--quiet",
        "patch",
        "create",
        "--repo",
        repository_id,
        "--title",
        title,
        "--description",
        body,
        "--base",
        base,
        "--head",
        head,
    ]

    try:
        completed = subprocess.run(
            command,
            check=False,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            timeout=timeout_secs,
        )
    except subprocess.TimeoutExpired as error:
        stderr = redact(truncate(error.stderr or "", max_output_bytes))
        raise PublisherError(f"aspen-cli timed out after {timeout_secs}s; stderr: {stderr}") from error
    except OSError as error:
        raise PublisherError(f"failed to execute aspen-cli: {error}") from error

    stdout = truncate(completed.stdout, max_output_bytes)
    stderr = redact(truncate(completed.stderr, max_output_bytes))
    if completed.returncode != 0:
        raise PublisherError(f"aspen-cli exited with {completed.returncode}; stderr: {stderr}")

    try:
        output = json.loads(stdout)
    except json.JSONDecodeError as error:
        raise PublisherError(f"aspen-cli stdout was not valid JSON: {error}") from error
    if not isinstance(output, dict):
        raise PublisherError("aspen-cli stdout JSON must be an object")
    return output


def build_response(request: dict[str, Any], output: dict[str, Any]) -> dict[str, str]:
    patch_id = output.get("id") or output.get("patch") or output.get("patch_id")
    if not isinstance(patch_id, str) or patch_id == "":
        raise PublisherError("aspen-cli JSON did not include a non-empty patch id")
    repository_id = required_string(request, "repository_id")
    return {
        "patch_id": patch_id,
        "handle": f"aspen://{repository_id}/patches/{patch_id}",
        "diagnostic": "created by aspen-cli patch create",
    }


def main() -> None:
    try:
        request = read_request()
        aspen_output = run_aspen_cli(request)
        response = build_response(request, aspen_output)
    except PublisherError as error:
        fail(str(error))
    print(json.dumps(response, separators=(",", ":")))


if __name__ == "__main__":
    main()
