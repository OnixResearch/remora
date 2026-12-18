## Context

Core `Effect::EscalateReview` currently carries a human-readable reason string. This slice keeps core unchanged and classifies known reasons in the CLI report projection so serialized report consumers get stable codes without changing core effect compatibility.

## Decisions

### Reason-code classification in shell report projection

**Choice:** Add a CLI-local serializable enum for escalation note reason codes and map known core reason strings to bounded snake-case JSON codes.

**Rationale:** This is the smallest compatible slice. Existing core effects and stored plan JSON remain unchanged, while operator report JSON gets machine-readable fields.

**Rejected alternative:** Replace core escalation reason strings with a core enum. That would be cleaner long term but broader because it changes core effect serialization compatibility.

## Bounds / Safety

- Codes are closed enum values serialized in snake case.
- Unknown future reason strings map to `unknown` rather than failing open or requiring text parsing.
- Notes continue to contain only neutral finding metadata.
