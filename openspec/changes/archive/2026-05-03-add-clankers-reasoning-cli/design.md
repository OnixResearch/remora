## Context

The deterministic core emits neutral `AskHermes` effects. The shell currently invokes `hermes --oneshot <prompt>` and validates typed JSON stdout. Clankers uses `--print <prompt> --mode plain` for one-shot output.

## Decisions

1. Add an explicit CLI profile field plus a reusable command-template seam rather than scattering provider-specific argv construction through the client.
   - Rationale: `./clankers` should be deliberate and reviewable, and future one-shot agents should only need a bounded template/profile instead of changes to request validation or orchestration logic.
2. Keep the existing command name and artifact names for compatibility.
   - Rationale: `AskHermes` remains the internal validated reasoning effect type; only the shell command shape changes.
3. Pass `--tools none --no-daemon` to Clankers by default.
   - Rationale: Changebot wants a bounded model reasoning call, not an ambient tool-using agent loop or daemon session.

## Risks

- Clankers output may include prose unless prompted correctly. Mitigation: keep the existing JSON-only prompt and typed Rust response validation.
- CLI drift between Clankers and Hermes. Mitigation: isolated invocation-shape tests and explicit dialect validation.
