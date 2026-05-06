## ADDED Requirements

### Requirement: Native Provider Families [r[forge-integration.native-provider-families]]

Changebot MUST natively support both HTTP API forge providers and Aspen forge providers through the same neutral shell boundary while keeping Git transport evidence separate from provider-native ChangeRequest publication evidence.

#### Scenario: HTTP provider remains native [r[forge-integration.native-provider-families.scenario.http-native]]

- GIVEN a repository configured for GitHub, Forgejo, or Gitea provider publication
- WHEN Changebot validates config, pushed-ref evidence, publication readiness, review retrieval, or review publication
- THEN it MUST use the provider's native HTTP API adapter without requiring Aspen-specific mapping evidence
- AND it MUST report neutral ChangeRequest, review, status, and publication results

#### Scenario: Aspen provider is native [r[forge-integration.native-provider-families.scenario.aspen-native]]

- GIVEN a repository configured for Aspen forge provider publication
- WHEN Changebot validates config, pushed-ref evidence, publication readiness, review retrieval, or review publication
- THEN it MUST use Aspen-native forge operations rather than HTTP pull-request endpoints
- AND it MUST report neutral ChangeRequest, review, status, and publication results

#### Scenario: Git transport is not provider publication [r[forge-integration.native-provider-families.scenario.transport-separated]]

- GIVEN a repository uses `git-remote-aspen`, SSH, HTTPS, local, or bare Git transport for branch push evidence
- WHEN Changebot records pushed-ref evidence
- THEN it MUST preserve transport evidence separately from provider-family publication evidence
- AND it MUST NOT infer that an Aspen transport implies Aspen Patch publication unless provider config explicitly selects Aspen forge

### Requirement: Aspen Native Provider Adapter [r[forge-integration.aspen-native-provider-adapter]]

The shell MUST provide an Aspen provider adapter that maps neutral ChangeRequest draft publication to Aspen Patch COB creation with explicit repository identity, base/head object identity mapping evidence, bounded request fields, and neutral result handles.

#### Scenario: Draft ChangeRequest maps to Aspen Patch COB [r[forge-integration.aspen-native-provider-adapter.scenario.create-patch]]

- GIVEN a prepared neutral ChangeRequest draft with title, body, base branch, head branch, pushed-ref evidence, and clean/check evidence
- AND Aspen provider config supplies an Aspen repository id and bounded provider endpoint or local command seam
- AND mapping evidence links the draft base and head Git SHA-1 commit ids to Aspen BLAKE3 commit ids for the same repository
- WHEN Changebot publishes through the Aspen adapter
- THEN it MUST create an Aspen Patch COB with the neutral title/body and mapped base/head BLAKE3 commit ids
- AND it MUST return a neutral `ChangeRequestResult` containing the Aspen patch id and a bounded Aspen-native handle

#### Scenario: Missing object mapping fails closed [r[forge-integration.aspen-native-provider-adapter.scenario.missing-mapping]]

- GIVEN an Aspen provider publication request has Git SHA-1 commit evidence but no matching BLAKE3 mapping evidence for base or head
- WHEN Changebot validates Aspen publication readiness
- THEN it MUST fail closed before any Aspen mutation
- AND it MUST emit a stable diagnostic naming the missing mapping field without attempting to derive or guess the BLAKE3 id

#### Scenario: Aspen adapter is optional at build and config time [r[forge-integration.aspen-native-provider-adapter.scenario.optional]]

- GIVEN Changebot is built or configured without Aspen provider support
- WHEN an operator selects Aspen provider publication
- THEN Changebot MUST fail closed with an explicit unsupported-provider diagnostic
- AND HTTP provider and Git-only workflows MUST continue to operate normally

### Requirement: Native Provider Capability Matrix [r[forge-integration.native-provider-capability-matrix]]

Provider capability negotiation MUST account for native provider family differences, including HTTP draft change requests, Aspen Patch COB creation, provider-native review/comment/status operations, and Git-only patch artifact publication.

#### Scenario: Capability matrix is provider-family explicit [r[forge-integration.native-provider-capability-matrix.scenario.explicit-matrix]]

- GIVEN operator policy requires draft ChangeRequest publication, review comments, review submission, status/check ingestion, or discovery
- WHEN Changebot validates the selected provider family
- THEN it MUST compare the policy against the selected provider's explicit capability matrix
- AND it MUST produce stable capability mismatch diagnostics for unsupported native operations

#### Scenario: Provider-native result handles stay neutral [r[forge-integration.native-provider-capability-matrix.scenario.neutral-handles]]

- GIVEN an HTTP provider returns an HTTP URL or Aspen returns an Aspen patch handle
- WHEN Changebot records publication or review results
- THEN it MUST expose bounded neutral result fields plus provider-family metadata
- AND deterministic core planning MUST NOT branch on provider-specific handle syntax
