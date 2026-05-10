#!/usr/bin/env bash
set -euo pipefail

script_dir="$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")" >/dev/null && pwd -P)"
repo_root="$(CDPATH= cd -- "$script_dir/.." >/dev/null && pwd -P)"
hermes_env="${CHANGEBOT_HERMES_ENV:-$repo_root/../../.hermes/.env}"
clankers_bin="${CHANGEBOT_CLANKERS_BIN:-$repo_root/../clankers/target/debug/clankers}"

if [[ -f "$hermes_env" ]]; then
  set -a
  # shellcheck disable=SC1090
  . "$hermes_env"
  set +a
fi

exec "$clankers_bin" "$@"
