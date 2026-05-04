## Why

Changebot can now publish anchored inline comments and report whether they landed inline or through fallback, but inline anchors only represent one terminal line. Multi-line findings lose range intent even when providers such as GitHub support explicit start/end line metadata.

## What Changes

- Extend neutral inline anchors with optional bounded range-start metadata.
- Map ranged anchors to provider endpoints only where the adapter has an explicit endpoint contract.
- Preserve safe fallback for providers without verified ranged inline support.

## Capabilities

### Modified Capabilities
- `code-review`: Review comments may carry explicit bounded inline range anchors.
- `forge-integration`: Provider adapters report or fallback based on ranged inline support without guessing positions.

## Impact

- **Files**: `changebot-core` review/effect types, GitHub/Forgejo adapters, CLI fixtures, docs/specs.
- **APIs**: Serialized anchors gain optional fields with serde defaults for compatibility.
- **Testing**: Core matching/validation plus provider request mapping and fallback tests.
