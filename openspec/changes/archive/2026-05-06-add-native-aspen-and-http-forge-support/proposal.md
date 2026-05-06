## Why

Changebot now has strong native HTTP-provider lanes for GitHub, Forgejo, and Gitea, plus a Git-only/patch-artifact lane. Aspen forge should be a first-class native provider rather than a special local workaround, while existing HTTP forges must remain equally native. Operators should be able to configure either provider family through the same neutral Changebot concepts: repository, transport, pushed-ref evidence, change request publication, review publication, status/check evidence, and scheduled discovery.

## What Changes

- **Provider-family split**: model Git transport and ChangeRequest provider capabilities separately so `git-remote-aspen` transport and HTTP provider APIs can coexist behind one neutral shell boundary.
- **Aspen native provider**: add an Aspen adapter that maps neutral ChangeRequest drafts to Aspen Patch COBs and maps review/status actions to Aspen native stores as follow-up phases.
- **HTTP provider parity**: keep GitHub/Forgejo/Gitea provider behavior native and explicit, with no Aspen-only assumptions leaking into existing adapters.
- **Operator config**: add config/report fields that identify provider family, transport kind, object identity mapping evidence, and provider-native result handles.

## Capabilities

### New Capabilities
- `forge-integration.native-provider-families`: explicit support for both HTTP API forges and Aspen forge as native provider families.
- `forge-integration.aspen-native-provider`: Aspen Patch COB draft publication through Changebot's neutral `ForgeClient` boundary.

### Modified Capabilities
- `forge-integration.neutral-model`: distinguish Git transport evidence from provider-native ChangeRequest publication evidence.
- `forge-integration.capability-negotiation`: provider capabilities include object identity mapping requirements such as SHA-1 to BLAKE3 evidence for Aspen.

## Impact

- **Files**: `changebot-core` forge domain types, `changebot-std` shell/provider adapters, CLI config/report structs, docs/examples, OpenSpec specs.
- **APIs**: likely adds `ForgeKind::Aspen`, provider-family/transport DTOs, Aspen adapter config/result mapping, and optional object-id mapping evidence.
- **Dependencies**: initial implementation should avoid a hard Aspen crate dependency in `changebot-core`; `changebot-std` may integrate through a CLI/JSON seam first, then an optional crate feature once Aspen exposes a stable library contract.
- **Testing**: token-free Aspen fixture/contract tests, existing HTTP provider regression tests, publication-readiness smoke, and Nix checks.
