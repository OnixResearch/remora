#!/usr/bin/env bash
set -euo pipefail

script_dir="$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")" >/dev/null && pwd -P)"
repo_root="$(CDPATH= cd -- "$script_dir/.." >/dev/null && pwd -P)"
hermes_env="${CHANGEBOT_HERMES_ENV:-$repo_root/../../.hermes/.env}"
clankers_bin="${CHANGEBOT_CLANKERS_BIN:-$repo_root/../clankers/target/debug/clankers}"

if [[ -f "$hermes_env" ]]; then
  openai_value="$(python3 - "$hermes_env" <<'PY'
import os
import shlex
import sys

path = sys.argv[1]
with open(path, encoding="utf-8", errors="ignore") as handle:
    for raw in handle:
        line = raw.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, value = line.split("=", 1)
        key = key.strip()
        if key.startswith("export "):
            key = key[len("export "):].strip()
        if key != "OPENAI_API_KEY":
            continue
        value = value.strip()
        try:
            print(shlex.split(value, posix=True)[0] if value else "")
        except ValueError:
            print(value.strip('"\''))
        break
PY
)"
  if [[ -n "$openai_value" ]]; then
    export OPENAI_API_KEY="$openai_value"
  fi
  unset openai_value
fi

exec "$clankers_bin" "$@"
