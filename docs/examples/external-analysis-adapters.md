# External analysis adapter registry

`changebot external-analysis --config` can accept a token-free adapter registry beside the external artifact paths. The registry is report-only metadata: it declares which external analyzers are allowed to hand artifacts to Changebot, but it does not grant forge write authority or mutate provider state.

```json
{
  "artifact_paths": ["docs/examples/external-analysis-adapter-artifact.json"],
  "adapters": [
    {
      "adapter_id": "vericoder-trajectory",
      "tool_kind": "VericoderMvp",
      "artifact_kinds": ["vericoder.trajectory-record.v1"],
      "capabilities": ["ReadOnlyAnalysis", "ProofChecking"],
      "advisory_label": "advisory-report-only"
    },
    {
      "adapter_id": "tigerstyle-quality",
      "tool_kind": "Tigerstyle",
      "artifact_kinds": ["tigerstyle.findings.v1"],
      "capabilities": ["ReadOnlyAnalysis", "QualityLinting"],
      "advisory_label": "advisory-report-only"
    }
  ],
  "max_artifact_bytes": 65536
}
```

Accepted adapter capabilities are intentionally advisory/read-only:

- `ReadOnlyAnalysis`
- `StaticAnalysis`
- `ProofChecking`
- `QualityLinting`
- `VulnerabilityScanning`

`ForgePublication`, `RepositoryMutation`, and other authority-bearing capabilities fail closed. The generated `external-analysis-input.json`, `external-analysis-report.json`, and orchestration report include adapter counts, per-tool summaries, advisory labels, and rejection diagnostic counts so radar/dashboard consumers can distinguish analyzer provenance without trusting it as write authority.
