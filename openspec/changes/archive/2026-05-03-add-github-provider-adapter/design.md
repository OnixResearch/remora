## Context

The current Forgejo/Gitea adapter already proves the shell-boundary pattern: provider request mapping, bounded HTTP transport, token redaction, neutral response parsing, review retrieval, and review publication. GitHub has similar pull-request and issue-comment routes, but different base URL shape and bearer authorization conventions.

## Goals / Non-Goals

**Goals:** add a bounded GitHub provider adapter and CLI wiring for publication/review paths.

**Non-Goals:** inline GitHub review threads, GraphQL, checks/status APIs, auto-merge, repository iteration, or scheduler locking.

## Decisions

### 1. Separate GitHub adapter module

**Choice:** Implement `github.rs` in `changebot-std` rather than extending core or forcing GitHub through Forgejo names.

**Rationale:** Keeps provider-specific API fields and route construction in the shell while allowing tests to assert GitHub-specific behavior.

**Alternative:** Generalize a shared pull-request HTTP adapter first. Rejected for this slice because it risks broad refactoring before a second provider is concretely available.

### 2. Explicit GitHub config

**Choice:** Add `publication.github` alongside `publication.forgejo`.

**Rationale:** Avoids ambient defaults and prevents GitHub publication from accidentally reusing Forgejo/Gitea configuration.

## Risks / Trade-offs

**Duplication with Forgejo/Gitea** → Accept short-term duplication for a small verified slice; extract shared helpers later if both adapters stabilize.

**GitHub inline comments need diff positions** → Keep summary/comment-thread publication only; fail closed for unsupported review patch/inline semantics.
