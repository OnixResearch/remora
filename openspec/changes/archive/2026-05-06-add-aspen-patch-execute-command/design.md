# Design

The execute path reuses `AspenForgeClient` validation and swaps the fixture recorder for a command-backed publisher. The command protocol is intentionally small and local-first:

- stdin: one `AspenPatchCreateRequest` JSON document.
- stdout: one `AspenPatchCreateResponse` JSON document.
- stderr: bounded diagnostic only, used in errors and never treated as a result.

This keeps Changebot independent from Aspen API churn while giving local Aspen dogfood runs a real mutation seam.
