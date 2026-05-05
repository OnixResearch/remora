## Context

`config/changebot/pipeline-default.ncl` exports `manifest` with `schema_version`, `config_exports`, and `lint_order`. `scripts/check-nickel-pipeline-configs.sh` currently shells out to `config lint` for each generated config.

## Decisions

### Manifest is explicit authority

`pipeline lint` MUST trust only explicit paths listed in the manifest. It MUST reject missing paths, duplicate kinds, unknown kinds, lint-order/config-export mismatches, and unsupported schema versions.

### Reuse existing lint validators

The command MUST call the same Rust helper path used by `config lint` so semantic artifact checks and structured diagnostics remain identical. The aggregate report is a shell artifact over the per-stage reports, not a new validator.

### Read-only by default

The command reads the manifest plus referenced config/artifact paths and optionally writes one aggregate report to `--output`. It must not run Nickel or any pipeline stage.

## Risks

- Relative path ambiguity: resolve relative manifest export paths against the current working directory for consistency with the existing Nickel manifest, and document that manifests should contain explicit repo-relative or absolute paths.
- Partial failures: continue linting later stages only when earlier stage success is not required by missing artifacts? Chosen behavior is fail-fast per stage order to keep output deterministic and avoid confusing cascades.
