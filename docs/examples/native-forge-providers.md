# Native forge provider descriptors

Changebot separates forge provider family from Git transport:

- HTTP API providers (`GitHub`, `Forgejo`, `Gitea`, `GitLab`) publish and review through provider-native HTTP APIs. They MUST NOT require Aspen object-id mapping fields.
- Aspen uses the `AspenForge` provider family and may use `git-remote-aspen` / `AspenRemoteHelper` transport for Git movement. Draft publication maps to Aspen Patch COB creation and requires explicit Git SHA-1 to Aspen BLAKE3 mapping evidence.
- Git-only repositories (`PlainGit`) can produce patch-series artifacts but do not advertise provider-backed draft ChangeRequest publication.

Token-free config lint examples:

```bash
changebot config lint --kind forge-provider --input docs/examples/native-forge-http-provider.json
changebot config lint --kind forge-provider --input docs/examples/native-forge-aspen-provider.json
changebot config lint --kind forge-provider --input docs/examples/native-forge-git-only-provider.json
```

The HTTP example intentionally has `"requires_object_id_mapping": false`; adding Aspen mapping requirements to GitHub/Forgejo/Gitea descriptors is rejected by config lint.
