## Why

`radar-demo --run` currently dogfoods external-analysis correlation using a pre-normalized `changebot.external-analysis.v1` fixture. After adding `external-analysis wrap-vericoder`, the real operator path for captured Vericoder trajectories still requires a manual smoke outside the demo fixture. A demo variant should continuously exercise the wrapper handoff so docs, configs, and report-only boundaries stay aligned.

## What Changes

- Add an explicit radar demo fixture mode that writes a raw captured Vericoder-style trajectory record.
- Generate copyable run commands that wrap the trajectory, import the wrapped artifact, and correlate it with extraction/Tiger Style radar outputs.
- Make `--run` execute the wrapper step before `external-analysis` and include its report in operator-visible run evidence.
- Keep the default demo behavior compatible and do not invoke external Vericoder binaries.

## Impact

- Files: `src/cli.rs`, README/operator docs, OpenSpec hermes-orchestration spec.
- Verification: focused demo/wrapper tests, live `radar-demo --external-source vericoder-wrapper --run` smoke, package/full checks.
