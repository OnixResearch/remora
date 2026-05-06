#!/usr/bin/env bash
set -euo pipefail

ROOT=${ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." >/dev/null && pwd)}
OUT_DIR=${OUT_DIR:-$(mktemp -d)}
if [[ -z "${CHANGEBOT_BIN:-}" ]]; then
  TARGET_DIR=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
  CHANGEBOT_BIN="$TARGET_DIR/debug/changebot"
fi

mkdir -p "$OUT_DIR"
fake_cli="$OUT_DIR/fake-aspen-cli"
fake_args="$OUT_DIR/fake-aspen-cli-args.json"
cat > "$fake_cli" <<'PY'
#!/usr/bin/env python3
import json, os, pathlib, sys
pathlib.Path(os.environ["FAKE_ASPEN_ARGS"]).write_text(json.dumps(sys.argv[1:], separators=(",", ":")) + "\n")
args = sys.argv[1:]
required = ["--json", "--quiet", "patch", "create", "--repo", "aspen-repo-1", "--title", "Update dependency", "--description", "Prepared by Changebot token-free Aspen dry-run fixture.", "--base", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "--head", "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"]
if args != required:
    print(json.dumps({"error":"unexpected argv", "args": args}), file=sys.stderr)
    sys.exit(2)
print(json.dumps({
  "id": "patch-from-native-cli",
  "title": "Update dependency",
  "state": "open",
  "base": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "head": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
  "labels": [],
  "revision_count": 0,
  "approval_count": 0,
  "created_at_ms": 1,
  "updated_at_ms": 1
}))
PY
python3 - "$fake_cli" <<'PY'
import pathlib, shutil, sys
path = pathlib.Path(sys.argv[1])
text = path.read_text()
python = shutil.which("python3")
if not python:
    raise SystemExit("python3 not found")
path.write_text(text.replace("#!/usr/bin/env python3", f"#!{python}", 1))
PY
chmod +x "$fake_cli"
publisher="$OUT_DIR/aspen-cli-patch-publisher.py"
cp "$ROOT/scripts/aspen-cli-patch-publisher.py" "$publisher"
chmod u+w "$publisher"
python3 - "$publisher" <<'PY'
import pathlib, shutil, sys
path = pathlib.Path(sys.argv[1])
text = path.read_text()
python = shutil.which("python3")
if not python:
    raise SystemExit("python3 not found")
path.write_text(text.replace("#!/usr/bin/env python3", f"#!{python}", 1))
PY
chmod +x "$publisher"

report="$OUT_DIR/aspen-patch-execute-report.json"
ASPEN_CLI="$fake_cli" \
FAKE_ASPEN_ARGS="$fake_args" \
"$CHANGEBOT_BIN" aspen-patch-execute \
  --input "$ROOT/docs/examples/aspen-patch-dry-run-input.json" \
  --publisher-command "$publisher" \
  --output-dir "$OUT_DIR/artifacts" > "$report"

python3 - "$report" "$fake_args" "$OUT_DIR/artifacts/aspen-patch-result.json" <<'PY'
import json, pathlib, sys
report = json.loads(pathlib.Path(sys.argv[1]).read_text())
args = json.loads(pathlib.Path(sys.argv[2]).read_text())
result = json.loads(pathlib.Path(sys.argv[3]).read_text())
assert report["status"] == "published", report
assert report["mode"] == "execute", report
assert result["id"] == "patch-from-native-cli", result
assert result["url"] == "aspen://aspen-repo-1/patches/patch-from-native-cli", result
assert "--base" in args and "--head" in args, args
assert "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" in args, args
assert "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb" in args, args
assert "ASPEN_TOKEN" not in json.dumps(report), report
assert "ASPEN_TICKET" not in json.dumps(report), report
print(json.dumps({"status":"pass","artifact_dir":str(pathlib.Path(sys.argv[3]).parent)}))
PY
