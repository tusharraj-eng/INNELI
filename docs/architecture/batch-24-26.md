# Batches 24–26: IDE and package foundations

## Batch 24 — LSP
- `inl-lsp` implements JSON-RPC Content-Length framing over stdio.
- Initialize/shutdown/exit lifecycle and document open/change/close notifications.
- Publishes lexer/compiler diagnostics.
- Completion, hover, go-to-definition and formatting providers are not yet implemented.

## Batch 25 — VS Code
- `.inl` language registration, TextMate grammar, snippets and language configuration.
- Extension launches `inneli lsp` through vscode-languageclient.

## Batch 26 — Package manager
- `inneli pkg init/add/list/lock` local manifest workflow.
- `inneli.toml` and deterministic `inneli.lock` metadata.
- No remote registry, downloads, semantic version solver, checksums or cache yet.
